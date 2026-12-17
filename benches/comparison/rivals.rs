use curie::PrefixMapping;
use prefixmap::PrefixMap as RudofMap;
use rudof_iri::IriS;
use sophia_api::prefix::{Prefix, PrefixMap as _};
use sophia_iri::{AsIri as _, Iri as SophiaIri};

use crate::corpus::Scale;

/// curie 0.1: an insertion-ordered map scanned for the first match; local
/// names are not checked.
pub struct Curie {
    map: PrefixMapping,
}

impl Curie {
    pub fn build(scale: &Scale) -> Self {
        let mut map = PrefixMapping::default();
        for (label, namespace) in scale.namespaces() {
            map.add_prefix(label, namespace).expect("valid prefix");
        }
        Self { map }
    }

    pub fn len(&self) -> usize {
        self.map.mappings().count()
    }

    pub fn abbreviate(&self, scale: &Scale) -> usize {
        scale
            .iris()
            .iter()
            .filter(|iri| self.map.shrink_iri(iri).is_ok())
            .count()
    }

    pub fn expand(&self, scale: &Scale) -> usize {
        scale
            .names()
            .iter()
            .map(|name| self.map.expand_curie_string(name).expect("expands").len())
            .sum()
    }
}

/// prefixmap (rudof): longest match over all aliases, rendered as text.
pub struct Rudof {
    map: RudofMap,
    iris: Vec<IriS>,
}

impl Rudof {
    pub fn build(scale: &Scale) -> Self {
        let mut map = RudofMap::new().without_rich_qualifying();
        for (label, namespace) in scale.namespaces() {
            map.add_prefix(label, IriS::new(namespace).expect("valid namespace"));
        }
        Self {
            map,
            iris: Vec::new(),
        }
    }

    /// The map plus the typed IRIs its abbreviation takes.
    pub fn prepare(scale: &Scale) -> Self {
        Self {
            iris: scale
                .iris()
                .iter()
                .map(|iri| IriS::new(iri).expect("valid IRI"))
                .collect(),
            ..Self::build(scale)
        }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn abbreviate(&self) -> usize {
        self.iris
            .iter()
            .filter(|iri| self.map.qualify_optional(iri).is_some())
            .count()
    }

    pub fn expand(&self, scale: &Scale) -> usize {
        scale
            .names()
            .iter()
            .map(|name| self.map.resolve(name).expect("expands").as_str().len())
            .sum()
    }
}

/// `sophia_api` 0.10: a slice of validated (prefix, namespace) pairs; the
/// expansion is validated as an IRI like ours.
pub struct Sophia {
    map: Vec<(Prefix<String>, SophiaIri<String>)>,
    iris: Vec<SophiaIri<String>>,
}

impl Sophia {
    pub fn build(scale: &Scale) -> Self {
        let map = scale
            .namespaces()
            .iter()
            .map(|(label, namespace)| {
                (
                    Prefix::new(label.clone()).expect("valid prefix"),
                    SophiaIri::new(namespace.clone()).expect("valid namespace"),
                )
            })
            .collect();
        Self {
            map,
            iris: Vec::new(),
        }
    }

    /// The map plus the typed IRIs its abbreviation takes.
    pub fn prepare(scale: &Scale) -> Self {
        Self {
            iris: scale
                .iris()
                .iter()
                .map(|iri| SophiaIri::new(iri.clone()).expect("valid IRI"))
                .collect(),
            ..Self::build(scale)
        }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn abbreviate(&self) -> usize {
        self.iris
            .iter()
            .filter(|iri| self.map.get_prefixed_pair(iri.as_iri()).is_some())
            .count()
    }

    pub fn expand(&self, scale: &Scale) -> usize {
        scale
            .names()
            .iter()
            .map(|name| {
                let (prefix, local) = name.split_once(':').expect("prefixed name");
                let namespace = self.map.get_namespace(prefix).expect("declared prefix");
                let mut text = String::with_capacity(namespace.as_str().len() + local.len());
                text.push_str(namespace.as_str());
                text.push_str(local);
                SophiaIri::new(text).expect("valid IRI").as_str().len()
            })
            .sum()
    }
}
