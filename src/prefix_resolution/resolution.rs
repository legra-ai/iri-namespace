//! [`PrefixResolution`] — the prefixes chosen for a document.

use super::finding::PrefixFinding;
use super::source::PrefixOrigin;
use crate::prefix_map::{PrefixBinding, PrefixMap};

/// One chosen prefix.
#[derive(Debug, Clone)]
pub struct ResolvedPrefix {
    binding: PrefixBinding,
    origin: PrefixOrigin,
}

impl ResolvedPrefix {
    pub(super) const fn new(binding: PrefixBinding, origin: PrefixOrigin) -> Self {
        Self { binding, origin }
    }

    /// The prefix and its namespace.
    #[must_use]
    pub const fn binding(&self) -> &PrefixBinding {
        &self.binding
    }

    /// Where the prefix comes from.
    #[must_use]
    pub const fn origin(&self) -> PrefixOrigin {
        self.origin
    }
}

/// The outcome of [`PrefixResolver::resolve`](super::PrefixResolver::resolve):
/// exactly one prefix for each required namespace, and the findings.
#[derive(Debug, Clone)]
pub struct PrefixResolution {
    // bounded: one per required namespace.
    prefixes: Vec<ResolvedPrefix>,
    // bounded: per required namespace, one per declared prefix it lost and
    // one near-duplicate.
    findings: Vec<PrefixFinding>,
}

impl PrefixResolution {
    pub(super) fn new(mut prefixes: Vec<ResolvedPrefix>, findings: Vec<PrefixFinding>) -> Self {
        prefixes.sort_unstable_by(|a, b| a.binding.label().block_order(b.binding.label()));
        Self { prefixes, findings }
    }

    /// The prefixes, in the order of a prefix block: see
    /// [`PrefixLabel::block_order`](crate::PrefixLabel::block_order).
    #[must_use]
    pub fn prefixes(&self) -> &[ResolvedPrefix] {
        &self.prefixes
    }

    /// The findings, ordered by the namespace they are about.
    #[must_use]
    pub fn findings(&self) -> &[PrefixFinding] {
        &self.findings
    }

    /// A map of the prefixes, for abbreviating the IRIs of the document,
    /// with bindings in block order.
    #[must_use]
    pub fn to_prefix_map(&self) -> PrefixMap {
        PrefixMap::from_distinct(self.prefixes.iter().map(|p| p.binding.clone()).collect())
    }
}
