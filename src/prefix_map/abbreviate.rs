//! IRI → prefixed name.

use borrow_or_share::Bos;
use iri_rfc3987::Iri;

use super::abbreviation::{Abbreviation, AbbreviationPolicy, FullIriReason};
use super::map::PrefixMap;
use super::namespace_index::{BindingIndex, Namespaces};
use crate::iri_split::IriSplit;
use crate::local_name::{EscapedLocalName, LocalGrammar};
use crate::name_syntax::{CandidateSelection, NameSyntax};

/// One usable (binding, local name) pair.
struct Candidate<'a> {
    binding: BindingIndex,
    local: EscapedLocalName<'a>,
}

impl PrefixMap {
    /// Abbreviate `iri` for `syntax`.
    ///
    /// Picks the longest matching namespace whose local part is valid or
    /// escapable (JSON-LD: the shortest compact IRI, ties broken
    /// lexicographically), then a base-relative reference where the syntax
    /// allows one, then the full IRI with a typed [`FullIriReason`].
    #[must_use]
    pub fn abbreviate<'a, T: Bos<str>>(
        &'a self,
        iri: &'a Iri<T>,
        syntax: NameSyntax,
    ) -> Abbreviation<'a> {
        self.abbreviate_str(iri.as_str(), syntax)
    }

    /// Abbreviate `iri` for `syntax`, dividing it where `policy` allows.
    ///
    /// [`AbbreviationPolicy::DeclaredNamespace`] is [`Self::abbreviate`].
    #[must_use]
    pub fn abbreviate_with<'a, T: Bos<str>>(
        &'a self,
        iri: &'a Iri<T>,
        syntax: NameSyntax,
        policy: AbbreviationPolicy,
    ) -> Abbreviation<'a> {
        let iri = iri.as_str();
        match policy {
            AbbreviationPolicy::DeclaredNamespace => self.abbreviate_str(iri, syntax),
            AbbreviationPolicy::SplitAtSeparator => self
                .abbreviate_split(iri, syntax)
                .unwrap_or_else(|reason| Abbreviation::Full { iri, reason }),
        }
    }

    fn abbreviate_split<'a>(
        &'a self,
        iri: &'a str,
        syntax: NameSyntax,
    ) -> Result<Abbreviation<'a>, FullIriReason> {
        let grammar = syntax
            .local_grammar()
            .ok_or(FullIriReason::NoPrefixedNames)?;
        let split = IriSplit::of_str(iri)?;
        let namespace = split.namespace();
        let binding = self
            .namespaces
            .deepest(Namespaces(&self.entries), namespace, namespace.len())
            .filter(|&(len, _)| len == namespace.len())
            .and_then(|(_, bindings)| {
                bindings
                    .iter()
                    .map(|&binding| &self.entries[binding as usize])
                    .find(|binding| binding.is_usable_in(syntax))
            })
            .ok_or(FullIriReason::NoMatchingNamespace)?;
        let local = grammar
            .escape(split.local())
            .map_err(|_| FullIriReason::LocalNameNotRepresentable)?;
        Ok(Abbreviation::Prefixed {
            prefix: binding.label(),
            local,
        })
    }

    /// [`Self::abbreviate`] over an IRI string the caller already
    /// validated.
    #[must_use]
    pub fn abbreviate_str<'a>(&'a self, iri: &'a str, syntax: NameSyntax) -> Abbreviation<'a> {
        let Some(grammar) = syntax.local_grammar() else {
            return Abbreviation::Full {
                iri,
                reason: FullIriReason::NoPrefixedNames,
            };
        };
        let mut matched = false;
        let chosen = match syntax.candidate_selection() {
            CandidateSelection::LongestNamespace => {
                self.longest(iri, syntax, grammar, &mut matched)
            }
            CandidateSelection::ShortestCompactIri => {
                self.shortest(iri, syntax, grammar, &mut matched)
            }
        };
        if let Some(candidate) = chosen {
            return Abbreviation::Prefixed {
                prefix: self.entries[candidate.binding as usize].label(),
                local: candidate.local,
            };
        }
        if syntax.allows_relative_iris()
            && let Some(reference) = self.base.as_ref().and_then(|b| b.relativize(iri))
        {
            return Abbreviation::Relative(reference);
        }
        let reason = if matched {
            FullIriReason::LocalNameNotRepresentable
        } else {
            FullIriReason::NoMatchingNamespace
        };
        Abbreviation::Full { iri, reason }
    }

    fn longest<'a>(
        &self,
        iri: &'a str,
        syntax: NameSyntax,
        grammar: LocalGrammar,
        matched: &mut bool,
    ) -> Option<Candidate<'a>> {
        let mut limit = iri.len();
        while let Some((len, bindings)) =
            self.namespaces
                .deepest(Namespaces(&self.entries), iri, limit)
        {
            if let Some(found) = self.try_namespace(iri, len, bindings, syntax, grammar, matched) {
                return Some(found);
            }
            limit = len.checked_sub(1)?;
        }
        None
    }

    fn shortest<'a>(
        &self,
        iri: &'a str,
        syntax: NameSyntax,
        grammar: LocalGrammar,
        matched: &mut bool,
    ) -> Option<Candidate<'a>> {
        let mut best: Option<Candidate<'a>> = None;
        let mut limit = iri.len();
        while let Some((len, bindings)) =
            self.namespaces
                .deepest(Namespaces(&self.entries), iri, limit)
        {
            for &binding in bindings {
                let one = core::slice::from_ref(&binding);
                if let Some(found) = self.try_namespace(iri, len, one, syntax, grammar, matched)
                    && best.as_ref().is_none_or(|b| self.is_better(&found, b))
                {
                    best = Some(found);
                }
            }
            let Some(next) = len.checked_sub(1) else {
                break;
            };
            limit = next;
        }
        best
    }

    fn is_better(&self, a: &Candidate<'_>, b: &Candidate<'_>) -> bool {
        let label_a = self.entries[a.binding as usize].label().as_str();
        let label_b = self.entries[b.binding as usize].label().as_str();
        let len_a = label_a.len() + 1 + a.local.as_str().len();
        let len_b = label_b.len() + 1 + b.local.as_str().len();
        let text_a = label_a.chars().chain([':']).chain(a.local.as_str().chars());
        let text_b = label_b.chars().chain([':']).chain(b.local.as_str().chars());
        len_a < len_b || (len_a == len_b && text_a.lt(text_b))
    }

    fn try_namespace<'a>(
        &self,
        iri: &'a str,
        len: usize,
        bindings: &[BindingIndex],
        syntax: NameSyntax,
        grammar: LocalGrammar,
        matched: &mut bool,
    ) -> Option<Candidate<'a>> {
        let binding = *bindings
            .iter()
            .find(|&&b| self.entries[b as usize].is_usable_in(syntax))?;
        *matched = true;
        let suffix = iri.get(len..)?;
        let local = grammar.escape(suffix).ok()?;
        Some(Candidate { binding, local })
    }
}
