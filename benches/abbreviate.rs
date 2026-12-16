//! Abbreviation throughput: IRIs per second against prefix maps of
//! growing size. Cost per IRI should stay flat as prefixes grow.
//!
//! Run with `cargo bench --bench abbreviate`.

use std::hint::black_box;
use std::time::Instant;

use iri_namespace::{NameSyntax, PrefixLabel, PrefixMap, RedeclarationPolicy};
use iri_rfc3987::Iri;

const IRIS: usize = 200_000;

fn build_map(prefixes: usize) -> PrefixMap {
    let mut map = PrefixMap::new(RedeclarationPolicy::Reject);
    for i in 0..prefixes {
        let label = PrefixLabel::try_new(format!("p{i}")).expect("label");
        let namespace =
            Iri::parse_owned(format!("http://example.org/vocab/{i}/terms#")).expect("namespace");
        map.declare(label, namespace).expect("unique");
    }
    map
}

fn iris(prefixes: usize) -> Vec<String> {
    (0..IRIS)
        .map(|i| format!("http://example.org/vocab/{}/terms#Term{i}", i % prefixes))
        .collect()
}

fn main() {
    for prefixes in [10, 100, 1_000, 10_000] {
        let map = build_map(prefixes);
        let inputs = iris(prefixes);
        for syntax in [NameSyntax::Turtle, NameSyntax::JsonLd, NameSyntax::RdfXml] {
            let start = Instant::now();
            let mut prefixed = 0usize;
            for iri in &inputs {
                if black_box(map.abbreviate_str(black_box(iri), syntax)).is_prefixed() {
                    prefixed += 1;
                }
            }
            let elapsed = start.elapsed();
            assert_eq!(prefixed, IRIS);
            #[allow(clippy::cast_precision_loss)]
            let per_second = IRIS as f64 / elapsed.as_secs_f64();
            println!(
                "{prefixes:>6} prefixes  {syntax:<8?}  {per_second:>12.0} IRIs/s  ({:?} per IRI)",
                elapsed / u32::try_from(IRIS).expect("fits"),
            );
        }
    }
}
