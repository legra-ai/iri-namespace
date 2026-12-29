//! [`DeclaredPrefixes`] — the tables, seen from label and from namespace.

use std::collections::BTreeMap;

use super::precedence::PrefixPrecedence;
use super::source::{PrefixOrigin, PrefixSource};
use crate::prefix_map::PrefixBinding;

/// One declaration of one table.
#[derive(Debug, Clone)]
pub(super) struct SourcedBinding {
    pub(super) source: PrefixSource,
    pub(super) binding: PrefixBinding,
}

impl SourcedBinding {
    pub(super) fn label(&self) -> &str {
        self.binding.label().as_str()
    }

    pub(super) fn namespace(&self) -> &str {
        self.binding.namespace().as_str()
    }

    pub(super) const fn origin(&self) -> PrefixOrigin {
        PrefixOrigin::Declared(self.source)
    }
}

/// The declarations by label and by namespace, independent of the order in
/// which they were made.
#[derive(Debug)]
pub(super) struct DeclaredPrefixes<'a> {
    /// The declaration that keeps each label.
    keepers: BTreeMap<&'a str, &'a SourcedBinding>,
    /// The declarations of each namespace: strongest source first, then in
    /// block order.
    by_namespace: BTreeMap<&'a str, Vec<&'a SourcedBinding>>,
}

impl<'a> DeclaredPrefixes<'a> {
    pub(super) fn new(declarations: &'a [SourcedBinding], precedence: PrefixPrecedence) -> Self {
        let rank = |declaration: &SourcedBinding| precedence.rank(declaration.source);
        let mut keepers: BTreeMap<&str, &SourcedBinding> = BTreeMap::new();
        let mut by_namespace: BTreeMap<&str, Vec<&SourcedBinding>> = BTreeMap::new();
        for declaration in declarations {
            keepers
                .entry(declaration.label())
                .and_modify(|keeper| {
                    if (rank(declaration), declaration.namespace())
                        < (rank(keeper), keeper.namespace())
                    {
                        *keeper = declaration;
                    }
                })
                .or_insert(declaration);
            by_namespace
                .entry(declaration.namespace())
                .or_default()
                .push(declaration);
        }
        for declarations in by_namespace.values_mut() {
            declarations.sort_by(|a, b| {
                let by_label = || a.binding.label().block_order(b.binding.label());
                rank(a).cmp(&rank(b)).then_with(by_label)
            });
            declarations.dedup_by(|later, kept| later.label() == kept.label());
        }
        Self {
            keepers,
            by_namespace,
        }
    }

    pub(super) fn labels(&self) -> impl Iterator<Item = &'a str> {
        self.keepers.keys().copied()
    }

    pub(super) fn namespaces(&self) -> impl Iterator<Item = &'a str> {
        self.by_namespace.keys().copied()
    }

    fn declarations_of(&self, namespace: &str) -> &[&'a SourcedBinding] {
        self.by_namespace.get(namespace).map_or(&[], Vec::as_slice)
    }

    /// The declaration whose prefix `namespace` has, if it keeps one.
    pub(super) fn held_by(&self, namespace: &str) -> Option<&'a SourcedBinding> {
        self.declarations_of(namespace)
            .iter()
            .copied()
            .find(|declaration| self.keepers[declaration.label()].namespace() == namespace)
    }

    /// The most trustworthy declaration of `namespace`.
    pub(super) fn best_of(&self, namespace: &str) -> Option<&'a SourcedBinding> {
        self.declarations_of(namespace)
            .iter()
            .copied()
            .min_by_key(|declaration| declaration.origin().doubt())
    }

    /// The declarations of `namespace` whose prefix another namespace keeps,
    /// each with the declaration that keeps it. If `namespace` keeps a prefix
    /// of some source, what weaker sources call it never mattered, so those
    /// are left out.
    pub(super) fn lost_by(
        &self,
        namespace: &'a str,
    ) -> impl Iterator<Item = (&'a SourcedBinding, &'a SourcedBinding)> {
        let declarations = self.declarations_of(namespace);
        let end = self
            .held_by(namespace)
            .and_then(|held| declarations.iter().rposition(|it| it.source == held.source))
            .map_or(declarations.len(), |last| last + 1);
        declarations[..end]
            .iter()
            .map(|&lost| (lost, self.keepers[lost.label()]))
            .filter(move |(_, keeper)| keeper.namespace() != namespace)
    }
}
