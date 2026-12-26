//! Properties of generated prefixes, whatever the namespaces are.

use std::collections::BTreeSet;

use iri_namespace::{
    AbbreviationPolicy, IriSplit, NameSyntax, PrefixBinding, PrefixLabel, PrefixNamer,
    PrefixOrigin, PrefixResolution, PrefixResolver, PrefixSource, TableDistance,
};
use iri_rfc3987::Iri;
use proptest::prelude::*;

mod common;
use common::{iri, label};

type Declared = (PrefixSource, String, String);

/// Few words, so that clashes and near-duplicates are common.
fn namespace() -> impl Strategy<Value = String> {
    let host = prop_oneof![
        Just("acme.org"),
        Just("www.acme.org"),
        Just("ACME.org"),
        Just("data.acme.org"),
        Just("acme.co.uk"),
        Just("xml.example"),
        Just("10.0.0.1"),
        Just("acme.org:81"),
    ];
    let segment = prop_oneof![
        4 => prop_oneof![
            Just("a"), Just("A"), Just("b"), Just("a-b"), Just("b.a"), Just("é"), Just("xmlns"),
            Just("v2"), Just("2024"), Just("ns"), Just("a."), Just("_"), Just("%C3%A9"),
            Just("1a"), Just("skos"), Just("a-https"),
        ].prop_map(str::to_owned),
        1 => "[a-zA-Z0-9._~!$&'()*+,;=:@é\u{B7}\u{301}漢-]{1,6}",
    ];
    let web = (
        prop_oneof![Just("http"), Just("https")],
        host,
        proptest::collection::vec(segment, 0..5),
        prop_oneof![Just("#"), Just("/"), Just("/#"), Just("")],
    )
        .prop_map(|(scheme, host, path, end)| {
            let path = path.join("/");
            let slash = if path.is_empty() { "" } else { "/" };
            format!("{scheme}://{host}{slash}{path}{end}")
        });
    prop_oneof![8 => web, 1 => "urn:[a-z]{2,3}(:[a-b0-9]{1,2}){0,3}:"]
}

fn declared() -> impl Strategy<Value = Vec<Declared>> {
    let source = prop_oneof![
        Just(PrefixSource::Project(TableDistance::NEAREST)),
        Just(PrefixSource::Project(TableDistance::NEAREST.above())),
        Just(PrefixSource::Document),
        Just(PrefixSource::BuiltIn),
    ];
    let prefix = prop_oneof![
        Just(""),
        Just("a"),
        Just("A"),
        Just("acme"),
        Just("a-b"),
        Just("skos"),
        Just("a-https"),
        Just("_x"),
    ]
    .prop_map(str::to_owned);
    proptest::collection::vec((source, prefix, namespace()), 0..8)
}

fn resolve(declared: &[Declared], required: &[String]) -> PrefixResolution {
    let mut resolver = PrefixResolver::new();
    for (source, prefix, namespace) in declared {
        resolver.declare(*source, PrefixBinding::new(label(prefix), iri(namespace)));
    }
    for namespace in required {
        resolver.require(&iri(namespace));
    }
    resolver.resolve()
}

fn outcome(resolution: &PrefixResolution) -> (Vec<(String, String)>, String) {
    let prefixes = resolution
        .prefixes()
        .iter()
        .map(|prefix| {
            let binding = prefix.binding();
            (
                binding.label().as_str().to_owned(),
                binding.namespace().as_str().to_owned(),
            )
        })
        .collect();
    (prefixes, format!("{:?}", resolution.findings()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1500))]

    #[test]
    fn the_order_of_presentation_does_not_matter(
        (declared, declared_again) in declared()
            .prop_flat_map(|all| (Just(all.clone()), Just(all).prop_shuffle())),
        (required, required_again) in proptest::collection::vec(namespace(), 0..25)
            .prop_flat_map(|all| (Just(all.clone()), Just(all).prop_shuffle())),
    ) {
        prop_assert_eq!(
            outcome(&resolve(&declared, &required)),
            outcome(&resolve(&declared_again, &required_again))
        );
    }

    #[test]
    fn every_namespace_gets_one_legal_label_of_its_own(
        declared in declared(),
        required in proptest::collection::vec(namespace(), 0..25),
    ) {
        let resolution = resolve(&declared, &required);
        let distinct: BTreeSet<&String> = required.iter().collect();
        let found: BTreeSet<&str> = resolution
            .prefixes()
            .iter()
            .map(|p| p.binding().namespace().as_str())
            .collect();
        prop_assert_eq!(found.len(), resolution.prefixes().len());
        prop_assert!(found.iter().copied().eq(distinct.iter().map(|n| n.as_str())));

        let mut seen = BTreeSet::new();
        for prefix in resolution.prefixes() {
            let text = prefix.binding().label().as_str();
            prop_assert!(seen.insert(text.to_owned()), "{} twice", text);
            match prefix.origin() {
                PrefixOrigin::Declared(source) => {
                    let namespace = prefix.binding().namespace().as_str();
                    let is_declared = declared
                        .iter()
                        .any(|d| (d.0, d.1.as_str(), d.2.as_str()) == (source, text, namespace));
                    prop_assert!(is_declared);
                }
                PrefixOrigin::Generated => {
                    prop_assert_eq!(text, text.to_lowercase());
                    prop_assert!(declared.iter().all(|d| d.1.to_lowercase() != text));
                    let label = PrefixLabel::try_new(text).unwrap();
                    prop_assert!(!label.is_default());
                    for syntax in NameSyntax::ALL {
                        prop_assert!(
                            syntax.accepts_prefix(&label) || !syntax.supports_prefixed_names(),
                            "{} in {:?}", text, syntax
                        );
                    }
                }
            }
        }
        let is_ordered = resolution
            .prefixes()
            .is_sorted_by(|a, b| a.binding().label().block_order(b.binding().label()).is_lt());
        prop_assert!(is_ordered);
    }

    #[test]
    fn a_split_term_is_written_with_its_prefix_and_read_back(
        namespace in namespace(), local in "[a-zA-Z0-9_.:%~é/#-]{0,5}",
    ) {
        let text = format!("{namespace}{local}");
        let Ok(term) = Iri::parse(text.as_str()) else { return Ok(()) };
        let mut resolver = PrefixResolver::new();
        let needed = resolver.require_for(&term);
        let map = resolver.resolve().to_prefix_map();
        let policy = AbbreviationPolicy::SplitAtSeparator;
        let written = map.abbreviate_with(&term, NameSyntax::Turtle, policy);
        prop_assert_eq!(written.is_prefixed(), needed.is_ok());
        if let Ok(split) = IriSplit::of(&term) {
            prop_assert_eq!(format!("{}{}", split.namespace(), split.local()), text.clone());
            prop_assert!(Iri::parse(split.namespace()).is_ok());
            let name = written.render(NameSyntax::Turtle);
            let read = map.expand_prefixed_name(&name, NameSyntax::Turtle).unwrap();
            prop_assert_eq!(read.as_str(), text);
        }
    }
}

/// Every namespace wants the same label at every step but the last ones.
/// Resolution that compared namespaces with each other would not finish.
#[test]
fn twenty_thousand_clashing_namespaces_are_resolved() {
    let mut resolver = PrefixResolver::new();
    for number in 0..20_000 {
        let namespace = format!("http://acme.org/v{number}/a/b/c/d/e/f/g/h/");
        resolver.require(&iri(&namespace));
    }
    let resolution = resolver.resolve();
    let labels: BTreeSet<&str> = resolution
        .prefixes()
        .iter()
        .map(|prefix| prefix.binding().label().as_str())
        .collect();
    assert_eq!(labels.len(), 20_000);
    assert!(labels.contains("acme-v7-a-b-c-d-e-f-g-h"));
}

proptest! {
    /// Labels given one at a time are as legal and as different as those of a
    /// whole set, and nobody gets a reserved one.
    #[test]
    fn a_namer_gives_every_namespace_a_label_of_its_own(
        namespaces in proptest::collection::btree_set(namespace(), 1..40),
        declared in declared(),
    ) {
        let mut namer = PrefixNamer::new(["w3"]);
        let mut taken = BTreeSet::from(["w3".to_owned()]);
        for (_, prefix, _) in &declared {
            namer.reserve(prefix);
            taken.insert(prefix.to_lowercase());
        }
        for namespace in &namespaces {
            let label = namer.name(&iri(namespace));
            prop_assert!(taken.insert(label.as_str().to_lowercase()), "{label} twice");
            for syntax in [NameSyntax::Turtle, NameSyntax::RdfXml] {
                prop_assert!(syntax.accepts_prefix(&label), "{label} in {syntax:?}");
            }
        }
    }

    /// The only namespace gets the label that a resolver gives it.
    #[test]
    fn a_namer_and_a_resolver_name_a_lone_namespace_alike(namespace in namespace()) {
        let mut resolver = PrefixResolver::new();
        resolver.require(&iri(&namespace));
        let resolved = resolver.resolve();
        let expected = resolved.prefixes()[0].binding().label().as_str().to_owned();
        let named = PrefixNamer::new([]).name(&iri(&namespace));
        prop_assert_eq!(named.as_str(), expected);
    }
}
