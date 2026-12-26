//! Where an IRI stands.

/// Where in a statement an IRI stands. Each place tends to repeat its own
/// namespace, so an [`Abbreviator`](crate::Abbreviator) looks there first.
/// The place never changes the result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IriPlace {
    /// The subject.
    Subject,
    /// The predicate.
    Predicate,
    /// The object.
    Object,
    /// The datatype of a literal.
    Datatype,
    /// The name of a graph.
    Graph,
}

impl IriPlace {
    pub(super) const COUNT: usize = 5;

    #[inline]
    pub(super) const fn index(self) -> usize {
        self as usize
    }
}
