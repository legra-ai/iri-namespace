//! [`NamespaceDifferences`] — namespaces that are almost the same.

use borrow_or_share::Bos;
use iri_rfc3987::Iri;

use super::shape::{Ending, NamespaceShape};

/// One small difference between two namespaces that are otherwise equal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NamespaceDifference {
    /// One is `http:`, the other `https:`.
    Scheme,
    /// One ends in `#`, the other in `/`.
    SeparatorKind,
    /// One ends in a `#` or `/` that the other does not have.
    MissingSeparator,
    /// The host of only one starts with `www.`.
    Www,
    /// The host names differ in letter case.
    HostCase,
}

impl core::fmt::Display for NamespaceDifference {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Scheme => "http or https",
            Self::SeparatorKind => "'#' or '/' at the end",
            Self::MissingSeparator => "a missing '#' or '/' at the end",
            Self::Www => "'www.' present or absent",
            Self::HostCase => "letter case of the host",
        })
    }
}

/// Everything in which two almost equal namespaces differ: at least one
/// [`NamespaceDifference`], each once, in the order of that type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NamespaceDifferences {
    // bounded: at most one of each `NamespaceDifference`.
    found: Vec<NamespaceDifference>,
}

impl NamespaceDifferences {
    /// How `a` and `b` differ, if they differ only in the ways that
    /// [`NamespaceDifference`] lists. `None` when they are equal, and when
    /// they differ in anything else.
    ///
    /// ```
    /// use iri_namespace::{NamespaceDifference, NamespaceDifferences};
    /// use iri_rfc3987::Iri;
    ///
    /// let skos = Iri::parse("http://www.w3.org/2004/02/skos/core#")?;
    /// let typo = Iri::parse("https://www.w3.org/2004/02/skos/core#")?;
    /// let found = NamespaceDifferences::between(&skos, &typo).expect("almost equal");
    /// assert!(found.iter().eq([NamespaceDifference::Scheme]));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn between<T: Bos<str>, U: Bos<str>>(a: &Iri<T>, b: &Iri<U>) -> Option<Self> {
        Self::between_str(a.as_str(), b.as_str())
    }

    pub(crate) fn between_str(a: &str, b: &str) -> Option<Self> {
        let (a, b) = (NamespaceShape::of(a), NamespaceShape::of(b));
        if a.family() != b.family() {
            return None;
        }
        let (host_a, www_a) = a.host_without_www();
        let (host_b, www_b) = b.host_without_www();
        let separator = if a.ending == b.ending {
            None
        } else if matches!(
            (a.ending, b.ending),
            (Ending::Hash, Ending::Slash) | (Ending::Slash, Ending::Hash)
        ) {
            Some(NamespaceDifference::SeparatorKind)
        } else {
            Some(NamespaceDifference::MissingSeparator)
        };
        let found: Vec<_> = [
            (a.scheme != b.scheme).then_some(NamespaceDifference::Scheme),
            separator,
            (www_a != www_b).then_some(NamespaceDifference::Www),
            (host_a != host_b).then_some(NamespaceDifference::HostCase),
        ]
        .into_iter()
        .flatten()
        .collect();
        (!found.is_empty()).then_some(Self { found })
    }

    /// The differences.
    pub fn iter(&self) -> impl Iterator<Item = NamespaceDifference> + '_ {
        self.found.iter().copied()
    }

    /// Words that tell `namespace` from the one it was compared with:
    /// `https`, `slash`, `bare`, `www`, …, joined by `-`.
    pub(crate) fn words(&self, namespace: &str) -> String {
        let shape = NamespaceShape::of(namespace);
        let words: Vec<&str> = self
            .iter()
            .map(|difference| match difference {
                NamespaceDifference::Scheme => shape.scheme,
                NamespaceDifference::SeparatorKind | NamespaceDifference::MissingSeparator => {
                    shape.ending.word()
                }
                NamespaceDifference::Www if shape.host_without_www().1 => "www",
                NamespaceDifference::Www => "no-www",
                NamespaceDifference::HostCase => "host-case",
            })
            .collect();
        words.join("-")
    }
}

impl core::fmt::Display for NamespaceDifferences {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        for (at, difference) in self.iter().enumerate() {
            let comma = if at == 0 { "" } else { ", " };
            write!(f, "{comma}{difference}")?;
        }
        Ok(())
    }
}
