//! Name scanning: `NameProduction::scan` over the shapes a Turtle lexer
//! meets — short and long ASCII local names, dotted names, escapes and
//! non-ASCII scalars — each followed by the byte that ends the token.
//!
//! Run with `cargo bench --bench name_scan`.

use std::hint::black_box;

use criterion::{Criterion, Throughput};
use iri_namespace::NameProduction;

/// `(case, production, token)`: each token is scanned in a window that
/// continues as a Turtle statement in a read buffer would.
const CASES: [(&str, NameProduction, &str); 7] = [
    ("prefix", NameProduction::PnPrefix, "rdfs"),
    ("short", NameProduction::PnLocal, "type"),
    ("medium", NameProduction::PnLocal, "hasParticipant_01"),
    (
        "long",
        NameProduction::PnLocal,
        "Concept-0123456789-abcdefghijklmnopqrstuvwxyz",
    ),
    ("dotted", NameProduction::PnLocal, "release.notes.v2"),
    ("escaped", NameProduction::PnLocal, "a%20b\\~c:d"),
    (
        "unicode",
        NameProduction::PnLocalSparql10,
        "caf\u{E9}-na\u{EF}ve",
    ),
];

fn scan(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("name_scan");
    for (case, production, token) in CASES {
        let window = format!("{token} ;\n    ex:next \"object\" .\n");
        assert_eq!(
            production.scan(window.as_bytes()).length(),
            token.len(),
            "{case}"
        );
        group.throughput(Throughput::Bytes(token.len() as u64));
        group.bench_function(case, |bencher| {
            bencher.iter(|| production.scan(black_box(window.as_bytes())));
        });
    }
    group.finish();
}

/// Under `cargo bench` (which passes `--bench`) run criterion; under
/// `cargo test --all-targets -- --test-threads=1`, whose arguments
/// criterion rejects, check every case once.
fn main() {
    if std::env::args().any(|argument| argument == "--bench") {
        let mut criterion = Criterion::default().configure_from_args();
        scan(&mut criterion);
        criterion.final_summary();
    } else {
        for (case, production, token) in CASES {
            let window = format!("{token} ;\n    ex:next \"object\" .\n");
            assert_eq!(
                production.scan(window.as_bytes()).length(),
                token.len(),
                "{case}"
            );
        }
    }
}
