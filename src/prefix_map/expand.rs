//! Prefixed name → IRI.

use iri_rfc3987::{Iri, IriRef};

use super::error::ExpansionError;
use super::map::PrefixMap;
use crate::name_syntax::NameSyntax;

impl PrefixMap {
    /// Expand `prefix` + lexical `local` (escapes still present) in
    /// `syntax`. A relative namespace (`RDFa`) is joined first and the
    /// result resolved against the map's base.
    ///
    /// # Errors
    ///
    /// See [`ExpansionError`].
    pub fn expand(
        &self,
        prefix: &str,
        local: &str,
        syntax: NameSyntax,
    ) -> Result<Iri<String>, ExpansionError> {
        let grammar = syntax
            .local_grammar()
            .ok_or(ExpansionError::NoPrefixedNames { syntax })?;
        let binding = self
            .get_in(prefix, syntax)
            .ok_or_else(|| ExpansionError::UnknownPrefix {
                prefix: prefix.to_owned(),
            })?;
        if !binding.is_readable_in(syntax) {
            return Err(ExpansionError::PrefixNotUsable {
                prefix: prefix.to_owned(),
                syntax,
            });
        }
        let suffix = grammar.unescape(local)?;
        if let Some(namespace) = binding.namespace().as_iri() {
            // Only the namespace's last component is validated again.
            return namespace.with_suffix(suffix.as_str()).map_err(|_| {
                ExpansionError::InvalidIri {
                    text: format!("{}{}", namespace.as_str(), suffix.as_str()),
                }
            });
        }
        let namespace = binding.namespace().as_str();
        let mut text = String::with_capacity(namespace.len() + suffix.as_str().len());
        text.push_str(namespace);
        text.push_str(suffix.as_str());
        self.resolve(&text)
    }

    /// Split `text` at its first `:` and expand it. For
    /// [`NameSyntax::RdfaSafeCurie`] the text must be wrapped in `[…]`.
    ///
    /// # Errors
    ///
    /// See [`ExpansionError`]; `_:label` yields
    /// [`ExpansionError::BlankNode`].
    pub fn expand_prefixed_name(
        &self,
        text: &str,
        syntax: NameSyntax,
    ) -> Result<Iri<String>, ExpansionError> {
        let body = if syntax == NameSyntax::RdfaSafeCurie {
            text.strip_prefix('[')
                .and_then(|t| t.strip_suffix(']'))
                .ok_or(ExpansionError::NotSafeCurie)?
        } else {
            text
        };
        let (prefix, local) = body.split_once(':').ok_or(ExpansionError::MissingColon)?;
        if prefix == "_" {
            return Err(ExpansionError::BlankNode {
                label: local.to_owned(),
            });
        }
        self.expand(prefix, local, syntax)
    }

    /// Resolve an IRI reference against the map's base IRI (RFC 3986
    /// §5.2). Absolute references are returned as-is.
    ///
    /// # Errors
    ///
    /// [`ExpansionError::InvalidIri`] when the reference is malformed or
    /// relative with no base set.
    pub fn resolve(&self, reference: &str) -> Result<Iri<String>, ExpansionError> {
        let invalid = || ExpansionError::InvalidIri {
            text: reference.to_owned(),
        };
        let parsed = IriRef::parse(reference).map_err(|_| invalid())?;
        if let Ok(absolute) = Iri::parse(reference) {
            return Iri::parse_owned(absolute.as_str().to_owned()).map_err(|_| invalid());
        }
        let base = self.base.as_ref().ok_or_else(invalid)?;
        parsed
            .resolve_against(base.document())
            .map_err(|_| invalid())
    }
}
