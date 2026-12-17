use std::fmt::Write;

/// One prefix-map size with its IRIs and prefixed names.
pub struct Scale {
    /// (label, namespace) pairs; no namespace is a prefix of another, so
    /// first-match and longest-match maps agree.
    namespaces: Vec<(String, String)>,
    iris: Vec<String>,
    names: Vec<String>,
}

impl Scale {
    /// Every tenth IRI matches no namespace.
    const UNMATCHED_EVERY: usize = 10;

    fn generate(prefixes: usize, items: usize) -> Self {
        let namespaces = (0..prefixes)
            .map(|index| {
                (
                    format!("p{index}"),
                    format!("http://example.org/vocab/{index}/terms#"),
                )
            })
            .collect();
        let mut iris = Vec::with_capacity(items);
        let mut names = Vec::with_capacity(items);
        for index in 0..items {
            let prefix = index * 7 % prefixes;
            let mut iri = String::with_capacity(48);
            if index % Self::UNMATCHED_EVERY == 0 {
                write!(iri, "http://other.example/{index}/Term{index}").unwrap();
            } else {
                write!(iri, "http://example.org/vocab/{prefix}/terms#Term{index}").unwrap();
            }
            iris.push(iri);
            names.push(format!("p{prefix}:Term{index}"));
        }
        Self {
            namespaces,
            iris,
            names,
        }
    }

    pub fn prefixes(&self) -> usize {
        self.namespaces.len()
    }

    pub fn namespaces(&self) -> &[(String, String)] {
        &self.namespaces
    }

    pub fn iris(&self) -> &[String] {
        &self.iris
    }

    pub fn names(&self) -> &[String] {
        &self.names
    }
}

/// A small and a large prefix map, each with the same number of inputs.
pub struct Corpus {
    small: Scale,
    large: Scale,
}

impl Corpus {
    const DEFAULT_ITEMS: usize = 200_000;
    /// The size used when `cargo test --all-targets` runs the benchmark
    /// without `--bench`, as a smoke test.
    const SMOKE_ITEMS: usize = 200;
    const SMALL_PREFIXES: usize = 16;
    const LARGE_PREFIXES: usize = 1_000;

    pub fn from_env() -> Self {
        let items = std::env::var("BENCH_ITEMS")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(if std::env::args().any(|arg| arg == "--bench") {
                Self::DEFAULT_ITEMS
            } else {
                Self::SMOKE_ITEMS
            });
        Self {
            small: Scale::generate(Self::SMALL_PREFIXES, items),
            large: Scale::generate(Self::LARGE_PREFIXES, items),
        }
    }

    pub fn small(&self) -> &Scale {
        &self.small
    }

    pub fn large(&self) -> &Scale {
        &self.large
    }

    pub fn items(&self) -> usize {
        self.small.iris.len()
    }
}
