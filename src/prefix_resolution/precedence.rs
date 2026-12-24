//! [`PrefixPrecedence`] — which source wins.

use super::source::{PrefixSource, TableDistance};

/// Which prefix wins when both the document and the project declare one. The
/// built-in table comes after both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PrefixPrecedence {
    /// The one of the document: its prefixes are part of how its authors
    /// write it.
    #[default]
    DocumentFirst,
    /// The one of the project: all its documents use the same prefixes.
    ProjectFirst,
}

/// The strength of a source, strongest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Rank {
    DocumentAbove,
    Project(TableDistance),
    DocumentBelow,
    BuiltIn,
}

impl PrefixPrecedence {
    pub(super) const fn rank(self, source: PrefixSource) -> Rank {
        match (source, self) {
            (PrefixSource::Document, Self::DocumentFirst) => Rank::DocumentAbove,
            (PrefixSource::Document, Self::ProjectFirst) => Rank::DocumentBelow,
            (PrefixSource::Project(distance), _) => Rank::Project(distance),
            (PrefixSource::BuiltIn, _) => Rank::BuiltIn,
        }
    }
}
