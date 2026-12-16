//! [`PrefixMap`] storage and declaration.

use std::collections::HashMap;

use iri_rfc3987::{Iri, IriRef};

use super::base::BaseIri;
use super::binding::PrefixBinding;
use super::error::PrefixMapError;
use super::trie::{BindingIndex, NamespaceTrie};
use crate::name_syntax::NameSyntax;
use crate::prefix_label::PrefixLabel;

/// What happens when a label is declared a second time with a different
/// namespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RedeclarationPolicy {
    /// Fail with [`PrefixMapError::DuplicatePrefix`] (writers, OWL/XML,
    /// any context that requires unique declarations).
    #[default]
    Reject,
    /// The later declaration wins and the replacement is reported as
    /// [`Declaration::Replaced`] (Turtle, `TriG`, SPARQL readers, where
    /// redeclaration is legal).
    Replace,
}

/// The outcome of a successful declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Declaration {
    /// A new label.
    Added,
    /// The label was already bound to the same namespace.
    Unchanged,
    /// The label was rebound; carries the previous namespace.
    Replaced {
        /// The namespace the label was bound to before.
        previous: IriRef<String>,
    },
}

/// An ordered, typed prefix → namespace map.
///
/// Pure data with no I/O and no global state, so a streaming reader or
/// writer owns one per document and updates it as declarations arrive.
/// Abbreviation walks a byte trie, so its cost per IRI is O(IRI length)
/// regardless of how many prefixes are declared.
#[derive(Debug, Clone, Default)]
pub struct PrefixMap {
    // bounded: one entry per declared prefix label.
    pub(super) entries: Vec<PrefixBinding>,
    // bounded: one entry per declared prefix label.
    by_label: HashMap<String, BindingIndex>,
    pub(super) trie: NamespaceTrie,
    pub(super) base: Option<BaseIri>,
    policy: RedeclarationPolicy,
}

impl PrefixMap {
    /// An empty map with the given redeclaration policy.
    #[must_use]
    pub fn new(policy: RedeclarationPolicy) -> Self {
        Self {
            policy,
            ..Self::default()
        }
    }

    /// Declare `label` → `namespace`.
    ///
    /// # Errors
    ///
    /// [`PrefixMapError::DuplicatePrefix`] under
    /// [`RedeclarationPolicy::Reject`] when the label is bound elsewhere.
    pub fn declare(
        &mut self,
        label: PrefixLabel<String>,
        namespace: impl Into<IriRef<String>>,
    ) -> Result<Declaration, PrefixMapError> {
        self.declare_binding(PrefixBinding::new(label, namespace))
    }

    /// Declare a fully configured binding (e.g. with a JSON-LD `@prefix`
    /// flag).
    ///
    /// # Errors
    ///
    /// As for [`Self::declare`].
    ///
    /// # Panics
    ///
    /// Panics if more than `u32::MAX` prefixes are declared.
    pub fn declare_binding(
        &mut self,
        binding: PrefixBinding,
    ) -> Result<Declaration, PrefixMapError> {
        let Some(&index) = self.by_label.get(binding.label().as_str()) else {
            let index = BindingIndex::try_from(self.entries.len()).expect("prefix count fits u32");
            self.trie.insert(binding.namespace().as_str(), index);
            self.by_label
                .insert(binding.label().as_str().to_owned(), index);
            self.entries.push(binding);
            return Ok(Declaration::Added);
        };
        let slot = &mut self.entries[index as usize];
        if slot.namespace().as_str() == binding.namespace().as_str() {
            *slot = binding;
            return Ok(Declaration::Unchanged);
        }
        if self.policy == RedeclarationPolicy::Reject {
            return Err(PrefixMapError::DuplicatePrefix {
                label: binding.label().as_str().to_owned(),
                existing: slot.namespace().as_str().to_owned(),
                attempted: binding.namespace().as_str().to_owned(),
            });
        }
        self.trie.remove(slot.namespace().as_str(), index);
        self.trie.insert(binding.namespace().as_str(), index);
        let previous = core::mem::replace(slot, binding).namespace().clone();
        Ok(Declaration::Replaced { previous })
    }

    /// Remove the binding for `label` (e.g. XML `xmlns=""` or a scope
    /// ending), returning it. Later bindings keep their relative order.
    ///
    /// # Panics
    ///
    /// Never: indices stay below the existing `u32` bound.
    pub fn undeclare(&mut self, label: &str) -> Option<PrefixBinding> {
        let index = self.by_label.remove(label)? as usize;
        let removed = self.entries.remove(index);
        self.trie = NamespaceTrie::default();
        for (position, binding) in self.entries.iter().enumerate() {
            let position = BindingIndex::try_from(position).expect("prefix count fits u32");
            self.trie.insert(binding.namespace().as_str(), position);
            self.by_label
                .insert(binding.label().as_str().to_owned(), position);
        }
        Some(removed)
    }

    /// Set (or clear) the base IRI used for relative IRIs.
    pub fn set_base(&mut self, base: Option<Iri<String>>) {
        self.base = base.map(BaseIri::new);
    }

    /// The base IRI.
    #[must_use]
    pub fn base(&self) -> Option<&Iri<String>> {
        self.base.as_ref().map(BaseIri::iri)
    }

    /// The binding for `label`.
    #[must_use]
    pub fn get(&self, label: &str) -> Option<&PrefixBinding> {
        self.by_label
            .get(label)
            .map(|&index| &self.entries[index as usize])
    }

    /// The binding for `label` under `syntax`'s matching rule: `RDFa`
    /// prefixes are case-insensitive (declare them lower-cased, as `RDFa`
    /// processors do); every other syntax matches exactly.
    #[must_use]
    pub fn get_in(&self, label: &str, syntax: NameSyntax) -> Option<&PrefixBinding> {
        if matches!(syntax, NameSyntax::Rdfa | NameSyntax::RdfaSafeCurie)
            && label.chars().any(char::is_uppercase)
        {
            return self.get(&label.to_lowercase());
        }
        self.get(label)
    }

    /// Bindings in declaration order.
    pub fn iter(&self) -> impl Iterator<Item = &PrefixBinding> {
        self.entries.iter()
    }

    /// Number of declared labels.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether nothing is declared.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The redeclaration policy.
    #[must_use]
    pub fn policy(&self) -> RedeclarationPolicy {
        self.policy
    }
}
