//! [`IriSplit`] — splitting an IRI into namespace + local name at its last
//! separator.

use borrow_or_share::Bos;
use iri_rfc3987::Iri;

use crate::local_name::LocalGrammar;
use crate::prefix_map::FullIriReason;

/// An IRI split after its last `#`, or else after its last `/`.
///
/// This is the split of a canonical form: it depends on the IRI alone, not
/// on which namespaces happen to be declared. An IRI that must be written in
/// full gives a [`FullIriReason`] instead:
///
/// | IRI | Result |
/// | --- | --- |
/// | `http://example.org/ns#Person` | `http://example.org/ns#` + `Person` |
/// | `http://example.org/ns/Person` | `http://example.org/ns/` + `Person` |
/// | `urn:uuid:…`, `mailto:a@b.example`, `http://example.org` | [`FullIriReason::NoSeparator`] |
/// | `http://example.org/ns#` | [`FullIriReason::EmptyLocalName`] |
/// | `http://example.org/ns#a/b`, `…/ns#a%20b`, `…/ns#a.` | [`FullIriReason::LocalNameNeedsEscape`] |
///
/// The two slashes in front of a host name separate nothing, so
/// `http://example.org` has no separator.
///
/// It differs from [`QNameSplit`](crate::QNameSplit), which looks for the
/// longest `NCName` at the end and so may split at any character:
/// `http://example.org/ns/1st` is `http://example.org/ns/` + `1st` here, and
/// `http://example.org/ns/1` + `st` there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IriSplit<'a> {
    namespace: &'a str,
    local: &'a str,
}

impl<'a> IriSplit<'a> {
    /// Split `iri`.
    ///
    /// # Errors
    ///
    /// Why the IRI must be written in full: [`FullIriReason::NoSeparator`],
    /// [`FullIriReason::EmptyLocalName`] or
    /// [`FullIriReason::LocalNameNeedsEscape`].
    pub fn of<T: Bos<str>>(iri: &'a Iri<T>) -> Result<Self, FullIriReason> {
        Self::of_str(iri.as_str())
    }

    /// [`Self::of`] over an IRI string the caller already validated.
    ///
    /// # Errors
    ///
    /// As for [`Self::of`].
    pub fn of_str(iri: &'a str) -> Result<Self, FullIriReason> {
        let split = Self::at_separator(iri).ok_or(FullIriReason::NoSeparator)?;
        if split.local.is_empty() {
            return Err(FullIriReason::EmptyLocalName);
        }
        if split.local.contains(['%', '\\']) || LocalGrammar::PnLocal.validate(split.local).is_err()
        {
            return Err(FullIriReason::LocalNameNeedsEscape);
        }
        Ok(split)
    }

    fn at_separator(iri: &'a str) -> Option<Self> {
        let start = Self::after_authority(iri);
        let tail = &iri[start..];
        let at = start + tail.rfind('#').or_else(|| tail.rfind('/'))? + 1;
        Some(Self {
            namespace: &iri[..at],
            local: &iri[at..],
        })
    }

    /// Where the path starts: behind `scheme://authority`, or behind
    /// `scheme:` when there is no authority.
    fn after_authority(iri: &str) -> usize {
        let Some(colon) = iri.find(':') else {
            return 0;
        };
        let Some(authority) = iri[colon + 1..].strip_prefix("//") else {
            return colon + 1;
        };
        colon + 3 + authority.find(['/', '?', '#']).unwrap_or(authority.len())
    }

    /// The namespace, ending in `#` or `/`.
    #[must_use]
    pub const fn namespace(&self) -> &'a str {
        self.namespace
    }

    /// The local name: never empty, and written in Turtle as it is.
    #[must_use]
    pub const fn local(&self) -> &'a str {
        self.local
    }
}
