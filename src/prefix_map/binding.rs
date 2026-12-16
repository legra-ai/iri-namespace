//! [`PrefixBinding`] — one declared prefix.

use iri_rfc3987::Iri;

use crate::chars::CharClass;
use crate::name_syntax::NameSyntax;
use crate::prefix_label::PrefixLabel;

/// The JSON-LD 1.1 `@prefix` flag of a term definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum JsonLdPrefixFlag {
    /// No `@prefix` entry: the term is usable as a prefix only when its
    /// IRI ends in a gen-delim (`:/?#[]@`), per JSON-LD 1.1 §4.4.
    #[default]
    Derived,
    /// `"@prefix": true`.
    Enabled,
    /// `"@prefix": false`.
    Disabled,
}

/// A prefix label bound to a namespace IRI.
#[derive(Debug, Clone)]
pub struct PrefixBinding {
    label: PrefixLabel<String>,
    namespace: Iri<String>,
    json_ld_prefix: JsonLdPrefixFlag,
}

impl PrefixBinding {
    /// Bind `label` to `namespace`.
    #[must_use]
    pub fn new(label: PrefixLabel<String>, namespace: Iri<String>) -> Self {
        Self {
            label,
            namespace,
            json_ld_prefix: JsonLdPrefixFlag::Derived,
        }
    }

    /// Set the JSON-LD `@prefix` flag.
    #[must_use]
    pub fn with_json_ld_prefix(mut self, flag: JsonLdPrefixFlag) -> Self {
        self.json_ld_prefix = flag;
        self
    }

    /// The prefix label.
    #[must_use]
    pub fn label(&self) -> &PrefixLabel<String> {
        &self.label
    }

    /// The namespace IRI.
    #[must_use]
    pub fn namespace(&self) -> &Iri<String> {
        &self.namespace
    }

    /// The JSON-LD `@prefix` flag.
    #[must_use]
    pub fn json_ld_prefix(&self) -> JsonLdPrefixFlag {
        self.json_ld_prefix
    }

    /// Whether this binding may be used as a prefix in `syntax`.
    #[must_use]
    pub fn is_usable_in(&self, syntax: NameSyntax) -> bool {
        syntax.accepts_prefix(&self.label)
            && (syntax != NameSyntax::JsonLd || self.is_json_ld_prefix())
    }

    fn is_json_ld_prefix(&self) -> bool {
        match self.json_ld_prefix {
            JsonLdPrefixFlag::Enabled => true,
            JsonLdPrefixFlag::Disabled => false,
            JsonLdPrefixFlag::Derived => self
                .namespace
                .as_str()
                .chars()
                .next_back()
                .is_some_and(CharClass::is_gen_delim),
        }
    }
}
