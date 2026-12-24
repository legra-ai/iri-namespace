//! [`RdfToolkitPrefixes`] — the namespace table and its lookups.

use iri_rfc3987::IriRef;

use super::rules::Rules;
use super::{RdfToolkitName, RdfToolkitNameError};
use crate::local_name::LocalGrammar;
use crate::prefix_label::PrefixLabel;

/// Abbreviates IRIs as [rdf-toolkit](https://github.com/edmcouncil/rdf-toolkit)
/// 2.0 does when it writes RDF/XML with a DTD subset and without a default
/// namespace, for writers that need the same bytes.
///
/// It differs from [`PrefixMap::abbreviate`](crate::PrefixMap::abbreviate)
/// with [`NameSyntax::RdfXml`](crate::NameSyntax::RdfXml):
///
/// - only the longest namespace that covers an IRI counts, also when the rest
///   is not a local name and a shorter namespace would do;
/// - of several prefixes for one namespace, the last in UTF-16 order counts;
/// - an attribute value takes local parts that are not `NCName`s, such as
///   `123`.
///
/// rdf-toolkit writes a different IRI in a few cases, for example for the
/// subject `http://e.org/a-b` under the namespace `http://e.org/a-`. Those are
/// [`RdfToolkitNameError::ChangesIri`] here.
#[derive(Debug, Clone, Default)]
pub struct RdfToolkitPrefixes {
    /// The longest namespace first, each namespace once.
    // bounded: one entry per declared namespace.
    entries: Vec<(IriRef<String>, PrefixLabel<String>)>,
}

impl FromIterator<(PrefixLabel<String>, IriRef<String>)> for RdfToolkitPrefixes {
    fn from_iter<I: IntoIterator<Item = (PrefixLabel<String>, IriRef<String>)>>(
        bindings: I,
    ) -> Self {
        let mut entries: Vec<_> = bindings
            .into_iter()
            .map(|(label, namespace)| (namespace, label))
            .collect();
        entries.sort_by(|(left, left_label), (right, right_label)| {
            Rules::length(right.as_str())
                .cmp(&Rules::length(left.as_str()))
                .then_with(|| Rules::compare(left.as_str(), right.as_str()))
                .then_with(|| Rules::compare(right_label.as_str(), left_label.as_str()))
        });
        entries.dedup_by(|later, kept| later.0.as_str() == kept.0.as_str());
        Self { entries }
    }
}

impl RdfToolkitPrefixes {
    /// The name of `iri` in an attribute value, or `None` when the value is
    /// the full IRI.
    ///
    /// # Errors
    ///
    /// [`RdfToolkitNameError::ChangesIri`] when rdf-toolkit's abbreviation
    /// stands for another IRI.
    pub fn attribute<'a>(
        &'a self,
        iri: &'a str,
    ) -> Result<Option<RdfToolkitName<'a>>, RdfToolkitNameError> {
        self.faithful(iri, |local| local)
    }

    /// As [`Self::attribute`], for the value of `rdf:about` on the node
    /// element of a subject, where rdf-toolkit takes the local part from the
    /// IRI alone and not from the namespace.
    ///
    /// # Errors
    ///
    /// As for [`Self::attribute`].
    pub fn subject<'a>(
        &'a self,
        iri: &'a str,
    ) -> Result<Option<RdfToolkitName<'a>>, RdfToolkitNameError> {
        self.faithful(iri, |_| Rules::subject_local(iri))
    }

    /// The name of `iri` as an XML element: a property or a type.
    ///
    /// # Errors
    ///
    /// [`RdfToolkitNameError::NoPrefix`] when there is no name, and the other
    /// variants when rdf-toolkit's element name is not legal XML or stands
    /// for another IRI.
    pub fn element<'a>(&'a self, iri: &'a str) -> Result<RdfToolkitName<'a>, RdfToolkitNameError> {
        let Some((namespace, label, local)) = self.find(iri) else {
            return Err(RdfToolkitNameError::NoPrefix);
        };
        Self::verify(namespace, local, iri)?;
        if label.is_default() {
            return Err(RdfToolkitNameError::DefaultNamespace);
        }
        LocalGrammar::NcName
            .validate(local)
            .map_err(RdfToolkitNameError::ElementName)?;
        Ok(RdfToolkitName::new(label.as_str(), local))
    }

    /// The namespace for which rdf-toolkit invents a prefix when `property`
    /// has none: up to the last `/` or `#`. `None` when there is neither.
    #[must_use]
    pub fn property_namespace(property: &str) -> Option<&str> {
        property.rfind(['/', '#']).map(|at| &property[..=at])
    }

    fn faithful<'a>(
        &'a self,
        iri: &'a str,
        written: impl FnOnce(&'a str) -> &'a str,
    ) -> Result<Option<RdfToolkitName<'a>>, RdfToolkitNameError> {
        match self.find(iri) {
            Some((namespace, label, local)) if !label.is_default() => {
                let local = written(local);
                Self::verify(namespace, local, iri)?;
                Ok(Some(RdfToolkitName::new(label.as_str(), local)))
            }
            _ => Ok(None),
        }
    }

    fn verify(namespace: &str, local: &str, iri: &str) -> Result<(), RdfToolkitNameError> {
        if iri.strip_prefix(namespace) == Some(local) {
            return Ok(());
        }
        Err(RdfToolkitNameError::ChangesIri {
            written: format!("{namespace}{local}"),
        })
    }

    /// The first entry that rdf-toolkit accepts, with the local part it takes.
    fn find<'a>(&'a self, iri: &'a str) -> Option<(&'a str, &'a PrefixLabel<String>, &'a str)> {
        for (namespace, label) in &self.entries {
            let namespace = namespace.as_str();
            match iri.strip_prefix(namespace) {
                Some(local) if !local.is_empty() => {
                    return Rules::is_local_part(local).then_some((namespace, label, local));
                }
                // An IRI that begins with a prefix and a colon is taken for
                // a name already abbreviated.
                _ => {
                    let rest = iri.strip_prefix(label.as_str());
                    if let Some(local) = rest.and_then(|rest| rest.strip_prefix(':')) {
                        return Some((namespace, label, local));
                    }
                }
            }
        }
        None
    }
}
