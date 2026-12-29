//! [`BuiltInPrefixes`] — the prefixes of well-known vocabularies.

use iri_rfc3987::Iri;

use crate::prefix_label::PrefixLabel;
use crate::prefix_map::PrefixBinding;

/// The prefixes of well-known vocabularies, for
/// [`PrefixSource::BuiltIn`](crate::PrefixSource::BuiltIn).
///
/// These are the vocabulary prefixes of the
/// [initial context of RDFa Core](https://www.w3.org/2011/rdfa-context/rdfa-1.1),
/// one prefix for each namespace, and those of SHACL, `GeoSPARQL`, the Asset
/// Description Metadata Schema, `VANN`, `DOAP` and `oboInOwl`, the annotations
/// of the OBO ontologies. Two choices: `dcterms` and not `dc` for the DCMI
/// terms, and `dc` for the older DCMI elements. A prefix is written as its
/// community writes it, with its capitals.
///
/// **The entries of this table are frozen**, as [`PrefixRules`](crate::PrefixRules)
/// is: a changed or removed entry changes documents that already exist. A new
/// entry is rare. It changes only the prefix of a document that uses the
/// namespace, declares no prefix for it, and has none from its project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BuiltInPrefixes;

impl BuiltInPrefixes {
    /// Every prefix with its namespace, in the order of the prefixes.
    pub const ALL: [(&'static str, &'static str); 42] = [
        ("adms", "http://www.w3.org/ns/adms#"),
        ("as", "https://www.w3.org/ns/activitystreams#"),
        ("cc", "http://creativecommons.org/ns#"),
        ("csvw", "http://www.w3.org/ns/csvw#"),
        ("ctag", "http://commontag.org/ns#"),
        ("dc", "http://purl.org/dc/elements/1.1/"),
        ("dcat", "http://www.w3.org/ns/dcat#"),
        ("dcterms", "http://purl.org/dc/terms/"),
        ("doap", "http://usefulinc.com/ns/doap#"),
        ("dqv", "http://www.w3.org/ns/dqv#"),
        ("duv", "https://www.w3.org/ns/duv#"),
        ("foaf", "http://xmlns.com/foaf/0.1/"),
        ("geo", "http://www.opengis.net/ont/geosparql#"),
        ("gr", "http://purl.org/goodrelations/v1#"),
        ("grddl", "http://www.w3.org/2003/g/data-view#"),
        ("ical", "http://www.w3.org/2002/12/cal/icaltzd#"),
        ("ldp", "http://www.w3.org/ns/ldp#"),
        ("ma", "http://www.w3.org/ns/ma-ont#"),
        ("oa", "http://www.w3.org/ns/oa#"),
        ("oboInOwl", "http://www.geneontology.org/formats/oboInOwl#"),
        ("odrl", "http://www.w3.org/ns/odrl/2/"),
        ("og", "http://ogp.me/ns#"),
        ("org", "http://www.w3.org/ns/org#"),
        ("owl", "http://www.w3.org/2002/07/owl#"),
        ("prov", "http://www.w3.org/ns/prov#"),
        ("qb", "http://purl.org/linked-data/cube#"),
        ("rdf", "http://www.w3.org/1999/02/22-rdf-syntax-ns#"),
        ("rdfs", "http://www.w3.org/2000/01/rdf-schema#"),
        ("rr", "http://www.w3.org/ns/r2rml#"),
        ("schema", "http://schema.org/"),
        ("sd", "http://www.w3.org/ns/sparql-service-description#"),
        ("sh", "http://www.w3.org/ns/shacl#"),
        ("sioc", "http://rdfs.org/sioc/ns#"),
        ("skos", "http://www.w3.org/2004/02/skos/core#"),
        ("skosxl", "http://www.w3.org/2008/05/skos-xl#"),
        ("sosa", "http://www.w3.org/ns/sosa/"),
        ("ssn", "http://www.w3.org/ns/ssn/"),
        ("time", "http://www.w3.org/2006/time#"),
        ("vann", "http://purl.org/vocab/vann/"),
        ("vcard", "http://www.w3.org/2006/vcard/ns#"),
        ("void", "http://rdfs.org/ns/void#"),
        ("xsd", "http://www.w3.org/2001/XMLSchema#"),
    ];

    /// The whole table as bindings.
    ///
    /// # Panics
    ///
    /// Never: every label and namespace of the table is valid.
    pub fn bindings() -> impl Iterator<Item = PrefixBinding> {
        Self::ALL.into_iter().map(|(label, namespace)| {
            let label = PrefixLabel::try_new(label.to_owned()).expect("a built-in label");
            let namespace = Iri::parse_owned(namespace.to_owned()).expect("a built-in namespace");
            PrefixBinding::new(label, namespace)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use iri_rfc3987::Iri;

    use super::BuiltInPrefixes;
    use crate::name_syntax::NameSyntax;
    use crate::{PrefixOrigin, PrefixResolver, PrefixSource};

    #[test]
    fn the_table_is_sorted_and_has_each_prefix_and_namespace_once() {
        assert!(BuiltInPrefixes::ALL.is_sorted_by(|a, b| a.0 < b.0));
        let namespaces: BTreeSet<_> = BuiltInPrefixes::ALL.iter().map(|it| it.1).collect();
        assert_eq!(namespaces.len(), BuiltInPrefixes::ALL.len());
        for binding in BuiltInPrefixes::bindings() {
            assert!(binding.is_usable_in(NameSyntax::Turtle));
            assert!(binding.is_usable_in(NameSyntax::RdfXml));
        }
    }

    /// The rules for a new prefix would make `obo-in-owl` of it.
    #[test]
    fn a_prefix_keeps_the_capitals_of_its_community() {
        let term = "http://www.geneontology.org/formats/oboInOwl#hasDbXref";
        let mut resolver = PrefixResolver::new();
        resolver.declare_all(PrefixSource::BuiltIn, BuiltInPrefixes::bindings());
        resolver.require_for(&Iri::parse(term).unwrap()).unwrap();
        let resolution = resolver.resolve();
        let [prefix] = resolution.prefixes() else {
            panic!("{resolution:?}");
        };
        assert_eq!(prefix.binding().label().as_str(), "oboInOwl");
        assert_eq!(
            prefix.origin(),
            PrefixOrigin::Declared(PrefixSource::BuiltIn)
        );
    }
}
