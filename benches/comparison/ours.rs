use iri_namespace::{NameSyntax, PrefixLabel, PrefixMap, RedeclarationPolicy};
use iri_rfc3987::Iri;

use crate::corpus::Scale;

/// iri-namespace's `PrefixMap`, in Turtle's name grammar.
pub struct Ours {
    map: PrefixMap,
}

impl Ours {
    pub fn build(scale: &Scale) -> Self {
        let mut map = PrefixMap::new(RedeclarationPolicy::Reject);
        for (label, namespace) in scale.namespaces() {
            let label = PrefixLabel::try_new(label.clone()).expect("valid label");
            let namespace = Iri::parse_owned(namespace.clone()).expect("valid namespace");
            map.declare(label, namespace).expect("unique label");
        }
        Self { map }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn abbreviate(&self, scale: &Scale) -> usize {
        scale
            .iris()
            .iter()
            .filter(|iri| {
                self.map
                    .abbreviate_str(iri, NameSyntax::Turtle)
                    .is_prefixed()
            })
            .count()
    }

    pub fn expand(&self, scale: &Scale) -> usize {
        scale
            .names()
            .iter()
            .map(|name| {
                self.map
                    .expand_prefixed_name(name, NameSyntax::Turtle)
                    .expect("expands")
                    .as_str()
                    .len()
            })
            .sum()
    }
}
