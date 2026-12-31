//! [`PrefixMap`] storage and declaration.

use iri_rfc3987::{Iri, IriRef};

use super::base::BaseIri;
use super::binding::PrefixBinding;
use super::error::PrefixMapError;
use super::label_index::LabelIndex;
use super::namespace_index::{BindingIndex, NamespaceIndex, Namespaces};
use crate::name_syntax::NameSyntax;
use crate::prefix_label::PrefixLabel;
use crate::standard_prefix::StandardPrefix;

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
/// Both indexes are sorted arrays of binding indices over the entries'
/// own text (eight bytes per binding for namespaces, four for labels), so
/// abbreviation costs one binary search plus a short walk up the matching
/// namespace's prefix chain.
#[derive(Debug, Clone, Default)]
pub struct PrefixMap {
    // bounded: one entry per declared prefix label.
    pub(super) entries: Vec<PrefixBinding>,
    labels: LabelIndex,
    pub(super) namespaces: NamespaceIndex,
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

    /// A map that already binds the [`StandardPrefix`]es of `syntax`.
    ///
    /// Under [`RedeclarationPolicy::Reject`] a document may then repeat a
    /// standard prefix with its own namespace, but not rebind it.
    ///
    /// # Panics
    ///
    /// Never: a syntax's standard labels are distinct.
    #[must_use]
    pub fn with_standard_prefixes(syntax: NameSyntax, policy: RedeclarationPolicy) -> Self {
        let mut map = Self::new(policy);
        for prefix in StandardPrefix::of(syntax) {
            map.declare_binding(prefix.binding())
                .expect("standard labels are distinct");
        }
        map
    }

    /// A [`RedeclarationPolicy::Reject`] map of bindings whose labels the
    /// caller knows to be distinct, indexed in one go.
    pub(crate) fn from_distinct(entries: Vec<PrefixBinding>) -> Self {
        Self {
            labels: LabelIndex::rebuild(&entries),
            namespaces: NamespaceIndex::rebuild(&entries),
            entries,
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
        let Some(index) = self.labels.get(&self.entries, binding.label().as_str()) else {
            let index = BindingIndex::try_from(self.entries.len()).expect("prefix count fits u32");
            self.entries.push(binding);
            self.labels.insert(&self.entries, index);
            self.namespaces.insert(Namespaces(&self.entries), index);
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
        self.namespaces.remove(Namespaces(&self.entries), index);
        let slot = &mut self.entries[index as usize];
        let previous = core::mem::replace(slot, binding).namespace().clone();
        self.namespaces.insert(Namespaces(&self.entries), index);
        Ok(Declaration::Replaced { previous })
    }

    /// Remove the binding for `label` (e.g. XML `xmlns=""` or a scope
    /// ending), returning it. Later bindings keep their relative order.
    pub fn undeclare(&mut self, label: &str) -> Option<PrefixBinding> {
        let index = self.labels.get(&self.entries, label)? as usize;
        let removed = self.entries.remove(index);
        self.labels = LabelIndex::rebuild(&self.entries);
        self.namespaces = NamespaceIndex::rebuild(&self.entries);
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
        self.labels
            .get(&self.entries, label)
            .map(|index| &self.entries[index as usize])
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

    /// Whether a declared namespace is longer than `namespace` and starts with
    /// it, and so takes some of its IRIs.
    pub(crate) fn extends(&self, namespace: &str) -> bool {
        self.namespaces
            .extends(Namespaces(&self.entries), namespace)
    }

    /// Bindings in declaration order.
    pub fn iter(&self) -> impl Iterator<Item = &PrefixBinding> {
        self.entries.iter()
    }

    /// Bindings in the order of a prefix block; see
    /// [`PrefixLabel::block_order`].
    #[must_use]
    pub fn in_block_order(&self) -> Vec<&PrefixBinding> {
        // bounded: one reference per declared prefix label.
        let mut bindings: Vec<_> = self.iter().collect();
        bindings.sort_by(|a, b| a.label().block_order(b.label()));
        bindings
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
