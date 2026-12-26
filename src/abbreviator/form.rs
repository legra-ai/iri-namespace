//! [`IriForm`] — how an [`Abbreviator`](crate::Abbreviator) writes an IRI.

use crate::local_name::EscapedLocalName;
use crate::prefix_map::FullIriReason;

/// A prefixed name, in the two parts that a writer copies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefixedName<'a> {
    head: &'a str,
    local: EscapedLocalName<'a>,
}

impl<'a> PrefixedName<'a> {
    #[inline]
    pub(super) const fn new(head: &'a str, local: EscapedLocalName<'a>) -> Self {
        Self { head, local }
    }

    /// The prefix label and the `:` after it.
    #[inline]
    #[must_use]
    pub const fn head(&self) -> &'a str {
        self.head
    }

    /// The prefix label.
    #[must_use]
    pub fn prefix(&self) -> &'a str {
        &self.head[..self.head.len() - 1]
    }

    /// The local name in lexical form.
    #[inline]
    #[must_use]
    pub const fn local(&self) -> &EscapedLocalName<'a> {
        &self.local
    }

    /// The length of the text in bytes.
    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.head.len() + self.local.as_str().len()
    }

    /// Never: the head has its `:`.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.head.is_empty()
    }

    /// Append the text, `prefix:local`.
    #[expect(clippy::inline_always, reason = "called for each IRI of a document")]
    #[inline(always)]
    pub fn append_to(&self, text: &mut Vec<u8>) {
        text.extend_from_slice(self.head.as_bytes());
        text.extend_from_slice(self.local.as_str().as_bytes());
    }
}

impl core::fmt::Display for PrefixedName<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.head)?;
        f.write_str(self.local.as_str())
    }
}

/// How one IRI is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IriForm<'a> {
    /// `prefix:local`.
    Prefixed(PrefixedName<'a>),
    /// A reference relative to the base IRI of the prefix map.
    Relative(&'a str),
    /// The full IRI.
    Full(FullIriReason),
    /// The full IRI, because a [`PrefixAdmission`](crate::PrefixAdmission)
    /// did not admit the prefix that fits.
    NotAdmitted,
}
