//! [`LocalGrammar`] — the local-name productions used by the W3C
//! semantic-web syntaxes.

use std::borrow::Cow;

use super::json_ld::JsonLdSuffix;
use super::ncname::NcNameLocal;
use super::pn_local::PnLocal;
use super::rdfa::CurieReference;
use super::sparql10::PnLocal10;
use super::{EscapedLocalName, IriSuffix, LocalNameError};

/// A local-name production.
///
/// | Variant | Production | Used by |
/// | --- | --- | --- |
/// | `PnLocal` | SPARQL 1.1 / Turtle `PN_LOCAL` with `PLX` | Turtle, `TriG`, SPARQL |
/// | `PnLocalSparql10` | SPARQL 1.0 `PN_LOCAL`, non-empty, no escapes | OWL 2 Functional, Manchester, OWL/XML |
/// | `NcName` | XML Namespaces `NCName` | RDF/XML `QName` |
/// | `JsonLdSuffix` | any non-empty text not starting with `//` | JSON-LD 1.1 compact IRI |
/// | `CurieReference` | RFC 3987 `irelative-ref` | `RDFa` 1.1 CURIE and safe CURIE |
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LocalGrammar {
    /// SPARQL 1.1 / Turtle `PN_LOCAL`, including `PERCENT` and
    /// `PN_LOCAL_ESC`. Percent sequences are kept verbatim in the IRI;
    /// backslash escapes are removed. The empty local name is valid
    /// (`ex:` is a `PNAME_NS` used as an IRI).
    PnLocal,
    /// SPARQL 1.0 `PN_LOCAL`, the production OWL 2 references for
    /// `abbreviatedIRI` (`PNAME_LN`): no `:`, no `%`, no escapes, and
    /// never empty.
    PnLocalSparql10,
    /// XML `NCName`. RDF/XML has no escape: an IRI whose suffix is not
    /// an `NCName` cannot be written as a `QName`.
    NcName,
    /// JSON-LD 1.1 compact IRI suffix (§4.4): any non-empty string that
    /// does not start with `//`.
    JsonLdSuffix,
    /// `RDFa` 1.1 CURIE `reference`: IRI-reference characters, empty
    /// allowed. Colons are allowed (W3C `RDFa` test 0293 expands
    /// `ex:column:test`); a leading `//` is rejected as ambiguous.
    CurieReference,
}

impl LocalGrammar {
    /// Validate `lexical` as a local name in its written (escaped) form.
    ///
    /// # Errors
    ///
    /// Returns the first grammar violation.
    pub fn validate(self, lexical: &str) -> Result<(), LocalNameError> {
        match self {
            Self::PnLocal => PnLocal::validate(lexical),
            Self::PnLocalSparql10 => PnLocal10::validate(lexical),
            Self::NcName => NcNameLocal::validate(lexical),
            Self::JsonLdSuffix => JsonLdSuffix::validate(lexical),
            Self::CurieReference => CurieReference::validate(lexical),
        }
    }

    /// Write the raw IRI `suffix` as a local name, escaping where the
    /// grammar has escapes.
    ///
    /// # Errors
    ///
    /// Returns an error when the suffix cannot be represented.
    pub fn escape(self, suffix: &str) -> Result<EscapedLocalName<'_>, LocalNameError> {
        let lexical = match self {
            Self::PnLocal => PnLocal::escape(suffix)?,
            other => {
                other.validate(suffix)?;
                Cow::Borrowed(suffix)
            }
        };
        Ok(EscapedLocalName::new(lexical))
    }

    /// Validate `lexical` and remove its escapes, yielding the raw IRI
    /// suffix it denotes.
    ///
    /// # Errors
    ///
    /// Returns the first grammar violation.
    pub fn unescape(self, lexical: &str) -> Result<IriSuffix<'_>, LocalNameError> {
        self.validate(lexical)?;
        let raw = match self {
            Self::PnLocal => PnLocal::unescape_valid(lexical),
            _ => Cow::Borrowed(lexical),
        };
        Ok(IriSuffix::new(raw))
    }

    /// Whether the empty string is a valid local name.
    #[must_use]
    pub const fn allows_empty(self) -> bool {
        matches!(self, Self::PnLocal | Self::CurieReference)
    }
}
