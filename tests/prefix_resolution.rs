//! Prefixes for a whole document: sources, clashes, near-duplicates.

use iri_namespace::{
    NamespaceDifference, NamespacesTable, PrefixBinding, PrefixFinding, PrefixOrigin,
    PrefixPrecedence, PrefixResolution, PrefixResolver, PrefixSource, TableDistance,
};

mod common;
use common::{iri, label};

type Declared<'a> = (PrefixSource, &'a str, &'a str);

const SKOS: &str = "http://www.w3.org/2004/02/skos/core#";
const SKOS_HTTPS: &str = "https://www.w3.org/2004/02/skos/core#";
const BUILT_IN_SKOS: Declared<'_> = (PrefixSource::BuiltIn, "skos", SKOS);

fn resolve(declared: &[Declared<'_>], required: &[&str]) -> PrefixResolution {
    resolve_with(PrefixPrecedence::DocumentFirst, declared, required)
}

fn resolve_with(
    precedence: PrefixPrecedence,
    declared: &[Declared<'_>],
    required: &[&str],
) -> PrefixResolution {
    let mut resolver = PrefixResolver::new().with_precedence(precedence);
    for &(source, prefix, namespace) in declared {
        resolver.declare(source, PrefixBinding::new(label(prefix), iri(namespace)));
    }
    for namespace in required {
        resolver.require(&iri(namespace));
    }
    resolver.resolve()
}

fn labels(resolution: &PrefixResolution) -> Vec<(&str, &str)> {
    resolution
        .prefixes()
        .iter()
        .map(|p| {
            let binding = p.binding();
            (binding.label().as_str(), binding.namespace().as_str())
        })
        .collect()
}

#[test]
fn clashing_labels_all_take_in_the_next_segment() {
    let resolution = resolve(
        &[],
        &[
            "https://spec.edmcouncil.org/fibo/ontology/FND/Utilities/Analytics/",
            "https://spec.edmcouncil.org/fibo/ontology/LOAN/LoansGeneral/Analytics/",
        ],
    );
    let found: Vec<_> = labels(&resolution).into_iter().map(|(l, _)| l).collect();
    assert_eq!(found, ["utilities-analytics", "loans-general-analytics"]);
    assert!(resolution.findings().is_empty());
}

#[test]
fn the_host_comes_after_the_segments() {
    let acme = "https://acme.org/vocab/shipping/";
    let other = "https://example.com/logistics/shipping/";
    assert_eq!(
        labels(&resolve(&[], &[acme, other])),
        [("acme-shipping", acme), ("logistics-shipping", other)]
    );
}

#[test]
fn a_known_prefix_is_never_given_out_nor_changed() {
    let mine = "https://acme.org/shipping/";
    let known = (PrefixSource::BuiltIn, "Shipping", "https://ship.example/#");
    let resolution = resolve(&[known], &[mine, known.2]);
    assert_eq!(
        labels(&resolution),
        [("Shipping", known.2), ("acme-shipping", mine)]
    );
    assert_eq!(resolution.prefixes()[1].origin(), PrefixOrigin::Generated);
    // Also when the known namespace is not used.
    assert_eq!(
        labels(&resolve(&[known], &[mine])),
        [("acme-shipping", mine)]
    );
}

#[test]
fn everything_readable_is_tried_before_a_digest() {
    assert_eq!(
        labels(&resolve(
            &[],
            &["https://acme.org/v1/a/", "https://acme.org/v2/a/"]
        )),
        [
            ("acme-v1-a", "https://acme.org/v1/a/"),
            ("acme-v2-a", "https://acme.org/v2/a/"),
        ]
    );
    assert_eq!(
        labels(&resolve(&[], &["https://acme.org/", "https://acme.com/"])),
        [
            ("acme-com", "https://acme.com/"),
            ("acme-org", "https://acme.org/"),
        ]
    );
    // Upper and lower case are the only difference.
    let resolution = resolve(&[], &["https://acme.org/a/", "https://acme.org/A/"]);
    for (found, _) in labels(&resolution) {
        assert!(found.starts_with("acme-a-") && found.len() == 15, "{found}");
    }
}

const NEAREST: PrefixSource = PrefixSource::Project(TableDistance::NEAREST);
const PARENT: PrefixSource = PrefixSource::Project(TableDistance::NEAREST.above());

#[test]
fn sources_are_asked_in_order() {
    let namespace = "http://a.example/x#";
    let all = [
        (PrefixSource::BuiltIn, "b", namespace),
        (PARENT, "parent", namespace),
        (NEAREST, "nearest", namespace),
        (PrefixSource::Document, "document", namespace),
    ];
    assert_eq!(labels(&resolve(&[], &[namespace])), [("x", namespace)]);
    for count in 1..=all.len() {
        assert_eq!(
            labels(&resolve(&all[..count], &[namespace])),
            [(all[count - 1].1, namespace)]
        );
    }
}

#[test]
fn a_prefix_of_a_nearer_source_is_passed_over_in_a_farther_one() {
    let (ours, theirs) = ("http://a.example/x#", "http://b.example/y#");
    let near = (PrefixSource::Document, "ex", ours);
    let far = (NEAREST, "ex", theirs);
    let farther = (PARENT, "why", theirs);
    // On to the next source that has a prefix.
    let resolution = resolve(&[far, near, farther], &[theirs, ours]);
    assert_eq!(labels(&resolution), [("ex", ours), ("why", theirs)]);
    // Or else to a generated one.
    let resolution = resolve(&[far, near], &[theirs, ours]);
    assert_eq!(labels(&resolution), [("y", theirs), ("ex", ours)]);
    assert_eq!(
        resolution.findings(),
        [PrefixFinding::PrefixConflict {
            prefix: label("ex"),
            kept_by: ours.to_owned(),
            kept_source: PrefixSource::Document,
            namespace: theirs.to_owned(),
            source: NEAREST,
            assigned: label("y"),
        }]
    );
    assert_eq!(
        resolution.findings()[0].to_string(),
        "prefix 'ex:' stays with <http://a.example/x#> (the document); \
         <http://b.example/y#> (the nearest project table) gets 'y:'"
    );
}

/// As BFO does: it has `dc` for the terms, and its own prefix for the older
/// elements, which the built-in table calls `dc`.
#[test]
fn a_namespace_that_keeps_a_prefix_is_not_reported_for_a_weaker_source() {
    let (terms, elements) = (
        "http://purl.org/dc/terms/",
        "http://purl.org/dc/elements/1.1/",
    );
    let declared = [
        (PrefixSource::Document, "dc", terms),
        (PrefixSource::Document, "dc11", elements),
        (PrefixSource::BuiltIn, "dc", elements),
    ];
    let resolution = resolve(&declared, &[terms, elements]);
    assert_eq!(labels(&resolution), [("dc", terms), ("dc11", elements)]);
    assert_eq!(resolution.findings(), []);
    // The document has no prefix for the elements, so the table counts.
    let resolution = resolve(&[declared[0], declared[2]], &[terms, elements]);
    assert_eq!(resolution.findings().len(), 1);
}

#[test]
fn a_prefix_that_a_stronger_source_takes_away_is_reported() {
    let (ours, theirs) = ("http://a.example/x#", "http://b.example/y#");
    let kept = (PrefixSource::Document, "ex", ours);
    let lost = (NEAREST, "ex", theirs);
    // Also if the namespace keeps the prefix of a weaker source, or another
    // one of the same source, whatever that is called.
    for held in [
        None,
        Some((PARENT, "why", theirs)),
        Some((NEAREST, "a", theirs)),
        Some((NEAREST, "why", theirs)),
    ] {
        let declared: Vec<_> = [kept, lost].into_iter().chain(held).collect();
        let resolution = resolve(&declared, &[ours, theirs]);
        assert_eq!(
            resolution.findings(),
            [PrefixFinding::PrefixConflict {
                prefix: label("ex"),
                kept_by: ours.to_owned(),
                kept_source: PrefixSource::Document,
                namespace: theirs.to_owned(),
                source: NEAREST,
                assigned: label(held.map_or("y", |(_, prefix, _)| prefix)),
            }]
        );
    }
}

#[test]
fn the_project_can_come_before_the_document() {
    let project_first = |declared: &[Declared<'_>], required: &[&str]| {
        resolve_with(PrefixPrecedence::ProjectFirst, declared, required)
    };
    let namespace = "http://a.example/x#";
    let all = [
        (PrefixSource::BuiltIn, "b", namespace),
        (PrefixSource::Document, "document", namespace),
        (PARENT, "parent", namespace),
        (NEAREST, "nearest", namespace),
    ];
    for count in 1..=all.len() {
        assert_eq!(
            labels(&project_first(&all[..count], &[namespace])),
            [(all[count - 1].1, namespace)]
        );
    }
    // The document loses a prefix that the project has for something else.
    let (ours, theirs) = ("http://a.example/x#", "http://b.example/y#");
    let project = (PARENT, "ex", ours);
    let document = (PrefixSource::Document, "ex", theirs);
    for required in [&[theirs, ours][..], &[theirs]] {
        let resolution = project_first(&[document, project], required);
        assert!(labels(&resolution).contains(&("y", theirs)));
        assert_eq!(
            resolution.findings(),
            [PrefixFinding::PrefixConflict {
                prefix: label("ex"),
                kept_by: ours.to_owned(),
                kept_source: PARENT,
                namespace: theirs.to_owned(),
                source: PrefixSource::Document,
                assigned: label("y"),
            }]
        );
    }
}

#[test]
fn project_tables_are_given_nearest_first() {
    let nearest: NamespacesTable = "a http://a.example/#\n".parse().unwrap();
    let parent: NamespacesTable =
        "a http://b.example/#\nc http://a.example/#\nb http://b.example/#"
            .parse()
            .unwrap();
    let mut resolver = PrefixResolver::new();
    resolver.declare_project([&nearest, &parent]);
    for namespace in ["http://a.example/#", "http://b.example/#"] {
        resolver.require(&iri(namespace));
    }
    let resolution = resolver.resolve();
    assert_eq!(
        labels(&resolution),
        [("a", "http://a.example/#"), ("b", "http://b.example/#")]
    );
    assert_eq!(
        resolution.prefixes()[1].origin(),
        PrefixOrigin::Declared(PARENT)
    );
}

#[test]
fn a_near_duplicate_is_reported_and_its_label_says_why() {
    let resolution = resolve(&[BUILT_IN_SKOS], &[SKOS_HTTPS]);
    assert_eq!(labels(&resolution), [("skos-https", SKOS_HTTPS)]);
    let [
        PrefixFinding::NearDuplicate {
            namespace,
            known,
            known_prefix,
            differences,
            ..
        },
    ] = resolution.findings()
    else {
        panic!("{:?}", resolution.findings());
    };
    assert_eq!((namespace.as_str(), known.as_str()), (SKOS_HTTPS, SKOS));
    assert_eq!(known_prefix.as_str(), "skos");
    assert!(differences.iter().eq([NamespaceDifference::Scheme]));
}

#[test]
fn every_kind_of_near_duplicate_has_a_readable_label() {
    for (namespace, expected) in [
        ("http://www.w3.org/2004/02/skos/core/", "skos-slash"),
        ("http://www.w3.org/2004/02/skos/core", "skos-bare"),
        ("http://www.w3.org/2004/02/skos/core/#", "skos-slash-hash"),
        ("http://w3.org/2004/02/skos/core#", "skos-no-www"),
        ("http://www.W3.org/2004/02/skos/core#", "skos-host-case"),
        (
            "https://w3.org/2004/02/skos/core/",
            "skos-https-slash-no-www",
        ),
    ] {
        let resolution = resolve(&[BUILT_IN_SKOS], &[namespace]);
        assert_eq!(labels(&resolution), [(expected, namespace)]);
        assert_eq!(resolution.findings().len(), 1);
    }
}

#[test]
fn a_mistyped_namespace_that_the_document_declares_is_reported_but_kept() {
    let typo = (PrefixSource::Document, "skos", SKOS_HTTPS);
    let resolution = resolve(&[BUILT_IN_SKOS, typo], &[SKOS_HTTPS]);
    assert_eq!(labels(&resolution), [("skos", SKOS_HTTPS)]);
    assert_eq!(resolution.findings().len(), 1);
    // With both in use, the built-in one loses its prefix and says so.
    let resolution = resolve(&[BUILT_IN_SKOS, typo], &[SKOS_HTTPS, SKOS]);
    assert_eq!(
        labels(&resolution),
        [("skos", SKOS_HTTPS), ("skos-http", SKOS)]
    );
    assert_eq!(resolution.findings().len(), 2);
}

#[test]
fn near_duplicates_without_a_known_one_are_named_after_the_first() {
    let (http, https) = ("http://a.example/x#", "https://a.example/x#");
    let resolution = resolve(&[], &[https, http]);
    assert_eq!(labels(&resolution), [("x", http), ("x-https", https)]);
    assert_eq!(resolution.findings().len(), 1);
}

#[test]
fn an_empty_prefix_is_first_and_lends_no_name() {
    let (http, https) = ("http://a.example/x#", "https://a.example/x#");
    let resolution = resolve(&[(PrefixSource::Document, "", http)], &[https, http]);
    assert_eq!(labels(&resolution), [("", http), ("x-https", https)]);
}

#[test]
fn terms_ask_for_their_own_namespace() {
    let mut resolver = PrefixResolver::new();
    for term in [
        "http://a.example/x#T",
        "http://a.example/x#U",
        "http://a.example/b/T",
    ] {
        resolver.require_for(&iri(term)).unwrap();
    }
    for full in [
        "urn:uuid:1",
        "http://a.example/c/",
        "http://a.example/d#a%20b",
    ] {
        assert!(resolver.require_for(&iri(full)).is_err());
    }
    assert_eq!(
        labels(&resolver.resolve()),
        [("b", "http://a.example/b/"), ("x", "http://a.example/x#")]
    );
}

#[test]
fn an_offered_namespace_gets_only_a_prefix_that_is_declared() {
    let page = "http://acme.org/pages/";
    let resolve = |declared: &[Declared<'_>]| {
        let mut resolver = PrefixResolver::new();
        for &(source, prefix, namespace) in declared {
            resolver.declare(source, PrefixBinding::new(label(prefix), iri(namespace)));
        }
        for link in ["Home", "", "a%20b"] {
            // The last two have no prefixed name.
            let is_split = resolver.offer_for(&iri(&format!("{page}{link}"))).is_ok();
            assert_eq!(is_split, link == "Home");
        }
        resolver.offer(&iri(SKOS_HTTPS));
        resolver.resolve()
    };
    // Not declared: no prefix, and no report about `https`.
    let resolution = resolve(&[BUILT_IN_SKOS]);
    assert!(resolution.prefixes().is_empty());
    assert!(resolution.findings().is_empty());
    let own = (PrefixSource::Document, "p", page);
    assert_eq!(labels(&resolve(&[own])), [("p", page)]);
    // Its only prefix belongs to a namespace of a stronger source.
    let taken = (PrefixSource::Document, "p", "http://other.example/");
    let weaker = (PrefixSource::BuiltIn, "p", page);
    assert!(resolve(&[taken, weaker]).prefixes().is_empty());
    // A declared one is reported as any other.
    let resolution = resolve(&[BUILT_IN_SKOS, (PrefixSource::Document, "s", SKOS_HTTPS)]);
    assert_eq!(resolution.findings().len(), 1);
}
