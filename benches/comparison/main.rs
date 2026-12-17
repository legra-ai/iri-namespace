//! Prefix-map throughput and peak heap use against the Rust crates that
//! abbreviate IRIs to prefixed names and expand them: curie, prefixmap
//! (rudof) and `sophia_api`'s `PrefixMap`. iri-namespace has no async API,
//! so every side runs synchronously.
//!
//! Run with `cargo bench --bench comparison`. `BENCH_ITEMS` sets the number
//! of IRIs and names; without `--bench`, as under `cargo test`, a small
//! corpus runs as a smoke test. `BENCH_SUBJECT=<index>` runs only that
//! subject repeatedly (`BENCH_REPEAT` times, default 10), for a profiler. `BENCH_RESULTS=<path>` also writes
//! the measurements as TSV for `scripts/competitor_watch.py`.

mod corpus;
mod measure;
mod ours;
mod rivals;
mod subjects;

use measure::{Measurement, PeakAllocator, Results};
use subjects::{Operation, Subject};

#[global_allocator]
static ALLOCATOR: PeakAllocator = PeakAllocator::new();

fn main() {
    let corpus = corpus::Corpus::from_env();
    println!(
        "corpus: {} IRIs and names against {} and {} prefixes",
        corpus.items(),
        corpus.small().prefixes(),
        corpus.large().prefixes(),
    );
    if let Some(subject) = Subject::from_env() {
        let repeat = std::env::var("BENCH_REPEAT")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(10);
        for _ in 0..repeat {
            subject.run(&corpus);
        }
        return;
    }
    println!("{}", Measurement::HEADER);
    let measurements: Vec<Measurement> = Subject::all()
        .map(|subject| {
            let measurement = Measurement::take(&ALLOCATOR, subject, &corpus);
            println!("{measurement}");
            measurement
        })
        .collect();
    for operation in Operation::ALL {
        let mut results = measurements
            .iter()
            .filter(|measurement| measurement.operation() == operation)
            .map(|measurement| (measurement.label(), measurement.result()));
        let (_, expected) = results.next().expect("our subject");
        for (label, result) in results {
            assert_eq!(result, expected, "{label} disagrees with ours");
        }
    }
    Results::from_env().write(&measurements);
}
