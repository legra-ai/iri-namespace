//! [`StandardPrefix`] — prefixes a syntax binds without a declaration.

use iri_rfc3987::Iri;

use crate::name_syntax::NameSyntax;
use crate::prefix_label::PrefixLabel;
use crate::prefix_map::PrefixBinding;

/// A prefix every document of a syntax may use without declaring it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StandardPrefix {
    /// `rdf:`
    Rdf,
    /// `rdfs:`
    Rdfs,
    /// `xsd:`
    Xsd,
    /// `owl:`
    Owl,
}

impl StandardPrefix {
    /// The four standard prefixes of the OWL 2 Structural Specification,
    /// §2.4.
    pub const OWL2: [Self; 4] = [Self::Rdf, Self::Rdfs, Self::Xsd, Self::Owl];

    /// The standard prefixes of `syntax`: those of OWL 2 for
    /// Functional-Style Syntax, Manchester Syntax and OWL/JSON, none for
    /// any other syntax.
    #[must_use]
    pub const fn of(syntax: NameSyntax) -> &'static [Self] {
        match syntax {
            NameSyntax::OwlFunctional | NameSyntax::OwlManchester | NameSyntax::OwlJson => {
                &Self::OWL2
            }
            _ => &[],
        }
    }

    /// The label, without its colon.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rdf => "rdf",
            Self::Rdfs => "rdfs",
            Self::Xsd => "xsd",
            Self::Owl => "owl",
        }
    }

    /// The namespace IRI.
    #[must_use]
    pub const fn namespace(self) -> &'static str {
        match self {
            Self::Rdf => "http://www.w3.org/1999/02/22-rdf-syntax-ns#",
            Self::Rdfs => "http://www.w3.org/2000/01/rdf-schema#",
            Self::Xsd => "http://www.w3.org/2001/XMLSchema#",
            Self::Owl => "http://www.w3.org/2002/07/owl#",
        }
    }

    /// The binding of this prefix to its namespace.
    ///
    /// # Panics
    ///
    /// Never: every standard label and namespace is valid.
    #[must_use]
    pub fn binding(self) -> PrefixBinding {
        let label = PrefixLabel::try_new(self.label().to_owned()).expect("standard prefix label");
        let namespace = Iri::parse_owned(self.namespace().to_owned()).expect("standard namespace");
        PrefixBinding::new(label, namespace)
    }
}
