//! [`PrefixFinding`] — what a person should know about the prefixes.

use super::source::{PrefixOrigin, PrefixSource};
use crate::prefix_generation::NamespaceDifferences;
use crate::prefix_label::PrefixLabel;

/// Something worth reporting about a namespace of the document. Nothing is
/// ever changed because of a finding: IRIs stay as they are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrefixFinding {
    /// Two namespaces are declared with one prefix. The stronger
    /// [`PrefixSource`] keeps it; within one source, the namespace that is
    /// first in code-point order. A weaker source than the one whose prefix
    /// the namespace keeps is not reported.
    PrefixConflict {
        /// The prefix both want.
        prefix: PrefixLabel<String>,
        /// The namespace that keeps it.
        kept_by: String,
        /// Where that is declared.
        kept_source: PrefixSource,
        /// The namespace of the document that loses it.
        namespace: String,
        /// Where that was declared.
        source: PrefixSource,
        /// The prefix it has instead.
        assigned: PrefixLabel<String>,
    },
    /// A namespace of the document is almost equal to a known one, so one of
    /// them may be a mistake.
    NearDuplicate {
        /// The namespace of the document.
        namespace: String,
        /// Where its prefix comes from.
        origin: PrefixOrigin,
        /// The namespace it resembles.
        known: String,
        /// The prefix of that namespace.
        known_prefix: PrefixLabel<String>,
        /// Where that prefix comes from.
        known_origin: PrefixOrigin,
        /// In what they differ.
        differences: NamespaceDifferences,
    },
}

impl PrefixFinding {
    /// The namespace of the document that this is about.
    #[must_use]
    pub fn namespace(&self) -> &str {
        match self {
            Self::PrefixConflict { namespace, .. } | Self::NearDuplicate { namespace, .. } => {
                namespace
            }
        }
    }
}

impl core::fmt::Display for PrefixFinding {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::PrefixConflict {
                prefix,
                kept_by,
                kept_source,
                namespace,
                source,
                assigned,
            } => write!(
                f,
                "prefix '{prefix}:' stays with <{kept_by}> ({kept_source}); \
                 <{namespace}> ({source}) gets '{assigned}:'",
            ),
            Self::NearDuplicate {
                namespace,
                known,
                known_prefix,
                known_origin,
                differences,
                ..
            } => write!(
                f,
                "<{namespace}> is almost <{known}>, known as '{known_prefix}:' \
                 ({known_origin}); they differ in: {differences}",
            ),
        }
    }
}
