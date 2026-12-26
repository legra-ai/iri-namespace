//! [`PrefixNamer`] — a prefix for one namespace at a time.

use borrow_or_share::Bos;
use iri_rfc3987::Iri;

use super::climb::{Climber, LabelAssigner};
#[cfg(doc)]
use super::rules::PrefixRules;
use crate::PrefixLabel;

/// Generates a prefix for each namespace as it comes, for a writer that
/// cannot wait until it knows all of them.
///
/// A namespace gets the first label of the [steps](PrefixRules#steps) that is
/// still free, so the labels depend on the order of the namespaces, and one
/// that is [almost equal](PrefixRules#almost-equal-namespaces) to another gets
/// a label from its own words. For labels that are the same in any order, give
/// all namespaces to a [`PrefixResolver`](crate::PrefixResolver).
///
/// ```
/// use iri_namespace::PrefixNamer;
/// use iri_rfc3987::Iri;
///
/// let mut namer = PrefixNamer::new(["skos"]);
/// let mut name = |namespace: &str| namer.name(&Iri::parse(namespace).unwrap()).to_string();
/// assert_eq!(name("https://example.com/vocab/shipping/"), "shipping");
/// assert_eq!(name("https://acme.org/shipping#"), "acme-shipping");
/// assert_eq!(name("https://www.w3.org/2004/02/skos/core#"), "w3-skos");
/// ```
///
/// Memory grows with the number of labels, so a caller limits how many it
/// asks for. Each takes a fixed number of steps at most, however many others
/// want the same label.
#[derive(Debug, Default)]
pub struct PrefixNamer {
    assigner: LabelAssigner,
}

impl PrefixNamer {
    /// A namer that never gives out the labels in `declared`, compared
    /// without regard to letter case.
    pub fn new<'l>(declared: impl IntoIterator<Item = &'l str>) -> Self {
        Self {
            assigner: LabelAssigner::new(declared),
        }
    }

    /// Never give out `label` from now on.
    pub fn reserve(&mut self, label: &str) {
        self.assigner.take(label);
    }

    /// A label for `namespace` that no other call gave or will give. The
    /// caller remembers it: a namespace that is named twice gets two labels.
    ///
    /// # Panics
    ///
    /// Never: every generated label is an `NCName`.
    pub fn name<T: Bos<str>>(&mut self, namespace: &Iri<T>) -> PrefixLabel<String> {
        let namespace = namespace.as_str();
        let label = self
            .assigner
            .assign(vec![Climber::new(namespace)])
            .remove(namespace)
            .expect("the assigner labels every namespace");
        PrefixLabel::try_new(label).expect("generated labels are NCNames")
    }
}
