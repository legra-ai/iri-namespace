//! [`PrefixLabel<T>`] — a prefix as declared in a prefix map: empty
//! (the default prefix) or a Unicode XML `NCName`.

use crate::chars::CharClass;
use crate::prefix::Prefix;

/// A declared prefix label.
///
/// Broader than [`Prefix`] (which is a non-empty ASCII `NCName`): the
/// empty label (`@prefix : <…>`) and Unicode `NCName`s are accepted.
/// Whether a label is usable in a particular syntax is decided by
/// [`NameSyntax::accepts_prefix`](crate::NameSyntax::accepts_prefix).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PrefixLabel<T>(T);

/// A prefix label that is neither empty nor an XML `NCName`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefixLabelError {
    /// The rejected label.
    pub label: String,
}

impl core::fmt::Display for PrefixLabelError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "prefix label is neither empty nor an NCName: {:?}",
            self.label
        )
    }
}

impl core::error::Error for PrefixLabelError {}

impl<T: AsRef<str>> PrefixLabel<T> {
    /// Validate `value` as empty or an `NCName`.
    ///
    /// # Errors
    ///
    /// Returns [`PrefixLabelError`] for any other string.
    pub fn try_new(value: T) -> Result<Self, PrefixLabelError> {
        let text = value.as_ref();
        if text.is_empty() || CharClass::is_ncname(text) {
            Ok(Self(value))
        } else {
            Err(PrefixLabelError {
                label: text.to_owned(),
            })
        }
    }

    /// The label text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }

    /// Whether this is the default (empty) prefix.
    #[must_use]
    pub fn is_default(&self) -> bool {
        self.as_str().is_empty()
    }

    /// Whether this label matches Turtle/SPARQL `PN_PREFIX` (or is empty):
    /// `PN_CHARS_BASE ((PN_CHARS | '.')* PN_CHARS)?`.
    #[must_use]
    pub fn is_pn_prefix(&self) -> bool {
        let text = self.as_str();
        text.is_empty()
            || (text.chars().next().is_some_and(CharClass::is_base) && !text.ends_with('.'))
    }

    /// The order of a prefix block: shorter labels first, counted in
    /// characters, then by Unicode code point. The empty label is therefore
    /// first.
    ///
    /// The [`Ord`] of this type is code-point order alone.
    #[must_use]
    pub fn block_order<U: AsRef<str>>(&self, other: &PrefixLabel<U>) -> core::cmp::Ordering {
        let (a, b) = (self.as_str(), other.as_str());
        // UTF-8 bytes sort like the code points they encode.
        (a.chars().count(), a).cmp(&(b.chars().count(), b))
    }

    /// Borrow as `PrefixLabel<&str>`.
    #[must_use]
    pub fn as_borrowed(&self) -> PrefixLabel<&str> {
        PrefixLabel(self.as_str())
    }

    /// Copy into an owned label.
    #[must_use]
    pub fn to_owned_label(&self) -> PrefixLabel<String> {
        PrefixLabel(self.as_str().to_owned())
    }
}

impl<T: AsRef<str>> From<Prefix<T>> for PrefixLabel<String> {
    fn from(prefix: Prefix<T>) -> Self {
        PrefixLabel(prefix.as_str().to_owned())
    }
}

impl<T: AsRef<str>> core::fmt::Display for PrefixLabel<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}
