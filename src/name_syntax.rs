//! [`NameSyntax`] — every concrete syntax that writes prefixed names.

use crate::local_name::LocalGrammar;
use crate::prefix_label::PrefixLabel;

/// A concrete RDF / OWL syntax, as far as prefixed names are concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NameSyntax {
    /// RDF 1.1/1.2 Turtle: `ex:local`, `PN_LOCAL` with escapes.
    Turtle,
    /// `TriG`: Turtle's prefixed names.
    TriG,
    /// SPARQL 1.1/1.2: same `PN_LOCAL` as Turtle.
    Sparql,
    /// N-Triples: no prefixed names, no relative IRIs.
    NTriples,
    /// N-Quads: no prefixed names, no relative IRIs.
    NQuads,
    /// OWL 2 Functional-Style Syntax: `prefixName:localName` per SPARQL
    /// 1.0 `PNAME_LN`; full IRIs as `<…>`.
    OwlFunctional,
    /// OWL 2 Manchester Syntax: `abbreviatedIRI` per SPARQL 1.0
    /// `PNAME_LN`; full IRIs as `<…>`.
    OwlManchester,
    /// OWL 2 XML: `abbreviatedIRI` text as in Functional Syntax.
    OwlXml,
    /// OWL/JSON: `prefixName:localName` per SPARQL 1.0 `PNAME_LN`; full
    /// IRIs as `<…>`. Both sit in JSON strings, whose escaping is the
    /// caller's.
    OwlJson,
    /// RDF/XML `QName`: non-empty `NCName` prefix and `NCName` local part.
    /// A predicate or element type whose IRI cannot be split this way
    /// cannot be written at all; see
    /// [`QNameSplit`](crate::QNameSplit).
    RdfXml,
    /// JSON-LD 1.1 compact IRI: term used as a prefix (`@prefix` flag or
    /// gen-delim rule), any suffix not starting with `//`.
    JsonLd,
    /// `RDFa` 1.1 CURIE `prefix:reference`.
    Rdfa,
    /// `RDFa` 1.1 safe CURIE `[prefix:reference]`.
    RdfaSafeCurie,
}

/// How a syntax picks among several matching namespaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CandidateSelection {
    /// The longest matching namespace whose local part is representable.
    LongestNamespace,
    /// The shortest rendered compact IRI, ties broken lexicographically
    /// (JSON-LD 1.1 IRI compaction).
    ShortestCompactIri,
}

impl NameSyntax {
    /// Every syntax.
    pub const ALL: [Self; 13] = [
        Self::Turtle,
        Self::TriG,
        Self::Sparql,
        Self::NTriples,
        Self::NQuads,
        Self::OwlFunctional,
        Self::OwlManchester,
        Self::OwlXml,
        Self::OwlJson,
        Self::RdfXml,
        Self::JsonLd,
        Self::Rdfa,
        Self::RdfaSafeCurie,
    ];

    /// The local-name grammar, or `None` when the syntax has no prefixed
    /// names.
    #[must_use]
    pub const fn local_grammar(self) -> Option<LocalGrammar> {
        match self {
            Self::Turtle | Self::TriG | Self::Sparql => Some(LocalGrammar::PnLocal),
            Self::OwlFunctional | Self::OwlManchester | Self::OwlXml | Self::OwlJson => {
                Some(LocalGrammar::PnLocalSparql10)
            }
            Self::RdfXml => Some(LocalGrammar::NcName),
            Self::JsonLd => Some(LocalGrammar::JsonLdSuffix),
            Self::Rdfa | Self::RdfaSafeCurie => Some(LocalGrammar::CurieReference),
            Self::NTriples | Self::NQuads => None,
        }
    }

    /// Whether the syntax has prefixed names at all.
    #[must_use]
    pub const fn supports_prefixed_names(self) -> bool {
        self.local_grammar().is_some()
    }

    /// Whether IRIs may be written relative to a base IRI.
    #[must_use]
    pub const fn allows_relative_iris(self) -> bool {
        matches!(
            self,
            Self::Turtle
                | Self::TriG
                | Self::Sparql
                | Self::RdfXml
                | Self::OwlXml
                | Self::JsonLd
                | Self::Rdfa
                | Self::RdfaSafeCurie
        )
    }

    /// How competing namespaces are ranked.
    #[must_use]
    pub const fn candidate_selection(self) -> CandidateSelection {
        match self {
            Self::JsonLd => CandidateSelection::ShortestCompactIri,
            _ => CandidateSelection::LongestNamespace,
        }
    }

    /// Whether `label` may be written as a prefix in this syntax.
    ///
    /// - Turtle family and OWL: `PN_PREFIX` or empty.
    /// - RDF/XML: non-empty, not reserved (`xml…`, case-insensitive).
    /// - JSON-LD: non-empty and not `_` (blank-node prefix).
    /// - `RDFa`: any `NCName` or empty, except `_`.
    #[must_use]
    pub fn accepts_prefix<T: AsRef<str>>(self, label: &PrefixLabel<T>) -> bool {
        let text = label.as_str();
        match self {
            Self::Turtle
            | Self::TriG
            | Self::Sparql
            | Self::OwlFunctional
            | Self::OwlManchester
            | Self::OwlXml
            | Self::OwlJson => label.is_pn_prefix(),
            Self::RdfXml => {
                !text.is_empty() && !text.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("xml"))
            }
            Self::JsonLd => !text.is_empty() && text != "_",
            Self::Rdfa | Self::RdfaSafeCurie => text != "_",
            Self::NTriples | Self::NQuads => false,
        }
    }

    /// Whether `label` may appear as a prefix when *reading* this
    /// syntax. Wider than [`Self::accepts_prefix`] for RDF/XML, where the
    /// default namespace (empty label) qualifies unprefixed element names
    /// and the reserved `xml` prefix is always bound.
    #[must_use]
    pub fn reads_prefix<T: AsRef<str>>(self, label: &PrefixLabel<T>) -> bool {
        match self {
            Self::RdfXml => true,
            other => other.accepts_prefix(label),
        }
    }

    /// Write `prefix:local` (or `[prefix:local]` for safe CURIEs).
    ///
    /// # Errors
    ///
    /// Propagates the writer's error.
    pub fn write_prefixed<W: core::fmt::Write>(
        self,
        out: &mut W,
        prefix: &str,
        local: &str,
    ) -> core::fmt::Result {
        if self == Self::RdfaSafeCurie {
            write!(out, "[{prefix}:{local}]")
        } else {
            write!(out, "{prefix}:{local}")
        }
    }

    /// Write a full or relative IRI reference in the syntax's IRI
    /// position: `<…>` for the Turtle family, N-Triples, the OWL text
    /// syntaxes and OWL/JSON; the bare reference for the XML, JSON-LD and
    /// `RDFa` syntaxes, whose IRIs sit in attribute values or strings. The
    /// caller applies XML or JSON string escaping.
    ///
    /// # Errors
    ///
    /// Propagates the writer's error.
    pub fn write_iri<W: core::fmt::Write>(self, out: &mut W, iri: &str) -> core::fmt::Result {
        match self {
            Self::Turtle
            | Self::TriG
            | Self::Sparql
            | Self::NTriples
            | Self::NQuads
            | Self::OwlFunctional
            | Self::OwlManchester
            | Self::OwlJson => write!(out, "<{iri}>"),
            Self::OwlXml | Self::RdfXml | Self::JsonLd | Self::Rdfa | Self::RdfaSafeCurie => {
                out.write_str(iri)
            }
        }
    }
}
