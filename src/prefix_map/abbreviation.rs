//! [`Abbreviation`] — the result of abbreviating one IRI.

use crate::local_name::EscapedLocalName;
use crate::name_syntax::NameSyntax;
use crate::prefix_label::PrefixLabel;

/// Why an IRI was left in full form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FullIriReason {
    /// The syntax has no prefixed names (N-Triples, N-Quads).
    NoPrefixedNames,
    /// No usable declared namespace is a prefix of the IRI.
    NoMatchingNamespace,
    /// A namespace matched, but the remaining local part cannot be
    /// written (or escaped) in the syntax's local-name grammar.
    LocalNameNotRepresentable,
    /// The IRI has no `#` or `/` to split at (`urn:uuid:…`, `mailto:…`).
    /// Only under [`AbbreviationPolicy::SplitAtSeparator`].
    NoSeparator,
    /// Nothing follows the last `#` or `/`: the IRI is itself a namespace.
    /// Only under [`AbbreviationPolicy::SplitAtSeparator`].
    EmptyLocalName,
    /// The local name holds a character that Turtle writes with a backslash
    /// or a percent escape, or cannot write at all. Only under
    /// [`AbbreviationPolicy::SplitAtSeparator`].
    LocalNameNeedsEscape,
}

/// Where an IRI may be divided into namespace and local name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AbbreviationPolicy {
    /// At the end of the longest declared namespace that fits, escaping the
    /// local name where the syntax can.
    #[default]
    DeclaredNamespace,
    /// Only where [`IriSplit`](crate::IriSplit) splits it. The result then
    /// depends on the IRI and the prefix of that one namespace, not on what
    /// else is declared, as a canonical form needs. No escape and no
    /// relative reference is ever written.
    SplitAtSeparator,
}

/// How one IRI is written in a given syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Abbreviation<'a> {
    /// `prefix:local`.
    Prefixed {
        /// The prefix label.
        prefix: &'a PrefixLabel<String>,
        /// The local name in lexical form.
        local: EscapedLocalName<'a>,
    },
    /// A reference relative to the map's base IRI.
    Relative(&'a str),
    /// The full IRI.
    Full {
        /// The IRI.
        iri: &'a str,
        /// Why it was not abbreviated.
        reason: FullIriReason,
    },
}

impl Abbreviation<'_> {
    /// Write this abbreviation in `syntax`'s term position.
    ///
    /// # Errors
    ///
    /// Propagates the writer's error.
    pub fn write_to<W: core::fmt::Write>(
        &self,
        syntax: NameSyntax,
        out: &mut W,
    ) -> core::fmt::Result {
        match self {
            Self::Prefixed { prefix, local } => {
                syntax.write_prefixed(out, prefix.as_str(), local.as_str())
            }
            Self::Relative(reference) => syntax.write_iri(out, reference),
            Self::Full { iri, .. } => syntax.write_iri(out, iri),
        }
    }

    /// Render to a new string.
    ///
    /// # Panics
    ///
    /// Never: writing to a `String` cannot fail.
    #[must_use]
    pub fn render(&self, syntax: NameSyntax) -> String {
        let mut out = String::new();
        self.write_to(syntax, &mut out)
            .expect("writing to a String cannot fail");
        out
    }

    /// Whether a prefixed name was produced.
    #[must_use]
    pub fn is_prefixed(&self) -> bool {
        matches!(self, Self::Prefixed { .. })
    }
}
