//! The [`Abbreviator`].

use std::borrow::Cow;

use super::admission::{AllPrefixes, PrefixAdmission, PrefixCandidate};
use super::clock::Clock;
use super::form::{IriForm, PrefixedName};
use super::place::IriPlace;
use super::remembered::{FullIri, Leaf};
use super::text_eq::TextEq as _;
use crate::local_name::{EscapedLocalName, LocalGrammar};
use crate::name_syntax::{CandidateSelection, NameSyntax};
use crate::prefix_map::{
    Abbreviation, Declaration, FullIriReason, PrefixBinding, PrefixMap, PrefixMapError,
};

/// Where the last namespace and the last full IRI of a place were found.
#[derive(Debug, Clone, Copy, Default)]
struct Hints {
    leaf: usize,
    full: usize,
}

/// Abbreviates many IRIs with one [`PrefixMap`], for the writer of a document.
///
/// The result is that of [`PrefixMap::abbreviate_str`]. As the IRIs of a
/// document share a few namespaces, it remembers the last ones, and finds most
/// names without a search. It holds at most four namespaces and four IRIs that
/// are written in full, and reuses their strings.
///
/// It owns the map, so what it remembers always fits the prefixes.
///
/// ```
/// use iri_namespace::{
///     Abbreviator, IriForm, IriPlace, NameSyntax, PrefixBinding, PrefixLabel, PrefixMap,
/// };
/// use iri_rfc3987::Iri;
///
/// let mut names = Abbreviator::new(PrefixMap::default(), NameSyntax::Turtle);
/// names.declare_binding(PrefixBinding::new(
///     PrefixLabel::try_new("ex".to_owned())?,
///     Iri::<String>::known("http://example.org/"),
/// ))?;
///
/// let mut text = Vec::new();
/// for iri in ["http://example.org/a", "http://example.org/b/c", "urn:d"] {
///     match names.abbreviate(iri, IriPlace::Subject) {
///         IriForm::Prefixed(name) => name.append_to(&mut text),
///         _ => text.extend_from_slice(format!("<{iri}>").as_bytes()),
///     }
///     text.push(b' ');
/// }
/// assert_eq!(text, br"ex:a ex:b\/c <urn:d> ");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct Abbreviator {
    prefixes: PrefixMap,
    syntax: NameSyntax,
    /// Whether the local names are those of Turtle.
    pn_local: bool,
    leaves: Clock<Leaf, 4>,
    full: Clock<FullIri, 4>,
    hints: [Hints; IriPlace::COUNT],
    /// The last prefix that was searched for, and its `:`.
    head: String,
}

impl Abbreviator {
    /// Abbreviate with `prefixes`, for `syntax`.
    #[must_use]
    pub fn new(prefixes: PrefixMap, syntax: NameSyntax) -> Self {
        Self {
            prefixes,
            syntax,
            pn_local: syntax.local_grammar() == Some(LocalGrammar::PnLocal),
            leaves: Clock::new(),
            full: Clock::new(),
            hints: [Hints::default(); IriPlace::COUNT],
            head: String::new(),
        }
    }

    /// The prefixes.
    #[inline]
    #[must_use]
    pub const fn prefixes(&self) -> &PrefixMap {
        &self.prefixes
    }

    /// The prefixes, without what was remembered.
    #[must_use]
    pub fn into_prefixes(self) -> PrefixMap {
        self.prefixes
    }

    /// The syntax of the names.
    #[must_use]
    pub const fn syntax(&self) -> NameSyntax {
        self.syntax
    }

    /// Declare a prefix, as [`PrefixMap::declare_binding`] does, and forget
    /// what that changes.
    ///
    /// # Errors
    ///
    /// As for [`PrefixMap::declare_binding`].
    pub fn declare_binding(
        &mut self,
        binding: PrefixBinding,
    ) -> Result<Declaration, PrefixMapError> {
        let namespace = binding.namespace().as_str();
        // A longer namespace takes IRIs from a shorter one, and a new one
        // gives a name to IRIs that had none.
        self.leaves
            .forget(|leaf| namespace.starts_with(leaf.namespace()));
        self.full.forget(|full| full.iri().starts_with(namespace));
        let declaration = self.prefixes.declare_binding(binding)?;
        if matches!(declaration, Declaration::Replaced { .. }) {
            self.forget();
        }
        Ok(declaration)
    }

    /// Forget all earlier IRIs, and which prefixes a [`PrefixAdmission`]
    /// admitted.
    pub fn forget(&mut self) {
        self.leaves.forget(|_| true);
        self.full.forget(|_| true);
    }

    /// Abbreviate `iri`, which the caller has validated.
    #[inline]
    pub fn abbreviate<'a>(&'a mut self, iri: &'a str, place: IriPlace) -> IriForm<'a> {
        self.abbreviate_if(iri, place, &mut AllPrefixes)
    }

    /// Abbreviate `iri` as far as `admission` admits it. Use
    /// [`Self::forget`] when it no longer admits a prefix.
    #[inline]
    pub fn abbreviate_if<'a, A: PrefixAdmission>(
        &'a mut self,
        iri: &'a str,
        place: IriPlace,
        admission: &mut A,
    ) -> IriForm<'a> {
        let leaf = self.leaf_of(iri, place);
        if let Some((slot, suffix)) = leaf
            && self.is_plain(suffix)
        {
            let local = EscapedLocalName::new(Cow::Borrowed(suffix));
            return IriForm::Prefixed(PrefixedName::new(self.leaves.get(slot).head(), local));
        }
        self.abbreviate_other(iri, place, leaf, admission)
    }

    /// Append the prefixed name of `iri`, or say that it has none. This is
    /// [`Self::abbreviate`] for a writer that has room for any name, and
    /// slightly faster.
    #[inline]
    pub fn append_name(&mut self, iri: &str, place: IriPlace, text: &mut Vec<u8>) -> bool {
        let leaf = self.leaf_of(iri, place);
        if let Some((slot, suffix)) = leaf
            && self.is_plain(suffix)
        {
            text.extend_from_slice(self.leaves.get(slot).head().as_bytes());
            text.extend_from_slice(suffix.as_bytes());
            return true;
        }
        match self.abbreviate_other(iri, place, leaf, &mut AllPrefixes) {
            IriForm::Prefixed(name) => {
                name.append_to(text);
                true
            }
            _ => false,
        }
    }

    /// The slot of the remembered namespace that starts `iri`, and the rest of
    /// `iri`.
    #[inline]
    fn leaf_of<'a>(&mut self, iri: &'a str, place: IriPlace) -> Option<(usize, &'a str)> {
        let hint = &mut self.hints[place.index()].leaf;
        let slot = self.leaves.find(hint, |leaf| leaf.starts(iri))?;
        Some((slot, &iri[self.leaves.get(slot).namespace().len()..]))
    }

    /// Abbreviate an IRI that has no plain name in the namespace `leaf`.
    #[inline]
    fn abbreviate_other<'a, A: PrefixAdmission>(
        &'a mut self,
        iri: &'a str,
        place: IriPlace,
        leaf: Option<(usize, &'a str)>,
        admission: &mut A,
    ) -> IriForm<'a> {
        if let Some((slot, suffix)) = leaf
            && let Some(local) = self.escape(suffix)
        {
            let name = PrefixedName::new(self.leaves.get(slot).head(), local);
            let candidate = PrefixCandidate::new(name.prefix(), iri, iri.len() - suffix.len());
            if name.local().is_escaped() && !admission.admits(candidate) {
                return IriForm::NotAdmitted;
            }
            return IriForm::Prefixed(name);
        }
        let hint = &mut self.hints[place.index()].full;
        if let Some(slot) = self.full.find(hint, |full| full.is(iri)) {
            return IriForm::Full(self.full.get(slot).reason());
        }
        self.search(iri, admission)
    }

    /// `suffix` in the lexical form of the syntax, if it has one.
    #[cold]
    fn escape<'a>(&self, suffix: &'a str) -> Option<EscapedLocalName<'a>> {
        self.syntax.local_grammar()?.escape(suffix).ok()
    }

    /// Whether `local` is a local name of Turtle as it is, told by its bytes:
    /// letters, digits and `_`, and `-` after the first.
    #[inline]
    fn is_plain(&self, local: &str) -> bool {
        const PLAIN: [bool; 256] = {
            let mut table = [false; 256];
            let mut byte = 0_u8;
            while byte < 0x80 {
                table[byte as usize] = byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-';
                byte += 1;
            }
            table
        };
        let local = local.as_bytes();
        self.pn_local
            && local.first().is_some_and(|first| *first != b'-')
            && local.iter().all(|byte| PLAIN[usize::from(*byte)])
    }

    /// Abbreviate `iri` without what is remembered, and remember it.
    #[inline(never)]
    fn search<'a, A: PrefixAdmission>(
        &'a mut self,
        iri: &'a str,
        admission: &mut A,
    ) -> IriForm<'a> {
        if self.has_no_namespace_of(iri) {
            let reason = FullIriReason::NoMatchingNamespace;
            return Self::write_full(&mut self.full, iri, reason, admission);
        }
        let reason = match self.prefixes.abbreviate_str(iri, self.syntax) {
            Abbreviation::Prefixed { prefix, local } => {
                let binding = self
                    .prefixes
                    .get(prefix.as_str())
                    .expect("the map has the prefix that it found");
                let namespace = binding.namespace().as_str();
                let candidate = PrefixCandidate::new(prefix.as_str(), iri, namespace.len());
                if !admission.admits(candidate) {
                    return IriForm::NotAdmitted;
                }
                self.head.clear();
                self.head.extend([prefix.as_str(), ":"]);
                let longest =
                    self.syntax.candidate_selection() == CandidateSelection::LongestNamespace;
                if longest && !self.prefixes.extends(namespace) {
                    let leaf = self.leaves.victim().get_or_insert_with(Leaf::default);
                    leaf.set(namespace, &self.head);
                }
                return IriForm::Prefixed(PrefixedName::new(&self.head, local));
            }
            Abbreviation::Relative(reference) => return IriForm::Relative(reference),
            Abbreviation::Full { reason, .. } => reason,
        };
        Self::write_full(&mut self.full, iri, reason, admission)
    }

    /// The full form of `iri`, remembered if it stays.
    fn write_full<'a, A: PrefixAdmission>(
        full: &mut Clock<FullIri, 4>,
        iri: &str,
        reason: FullIriReason,
        admission: &mut A,
    ) -> IriForm<'a> {
        if admission.stays_full(iri) {
            full.victim()
                .get_or_insert_with(|| FullIri::new(reason))
                .set(iri, reason);
        }
        IriForm::Full(reason)
    }

    /// Whether no namespace starts `iri`. Only a short table is looked
    /// through: the map searches a longer one faster.
    #[inline]
    fn has_no_namespace_of(&self, iri: &str) -> bool {
        const SHORT: usize = 8;
        self.prefixes.len() <= SHORT
            && self.pn_local
            && self.prefixes.base().is_none()
            && self
                .prefixes
                .iter()
                .all(|binding| !iri.text_starts_with(binding.namespace().as_str()))
    }
}
