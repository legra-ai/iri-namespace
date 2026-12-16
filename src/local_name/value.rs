//! Typed local-name values: the lexical (escaped) form and the raw IRI
//! suffix it denotes.

use std::borrow::Cow;

/// A local name in the lexical form of one syntax: escaped where the
/// syntax has escapes, validated against its grammar.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EscapedLocalName<'a>(Cow<'a, str>);

impl<'a> EscapedLocalName<'a> {
    pub(crate) fn new(text: Cow<'a, str>) -> Self {
        Self(text)
    }

    /// The lexical form.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether escaping had to change the IRI suffix.
    #[must_use]
    pub fn is_escaped(&self) -> bool {
        matches!(self.0, Cow::Owned(_))
    }

    /// Take ownership of the lexical form.
    #[must_use]
    pub fn into_owned(self) -> EscapedLocalName<'static> {
        EscapedLocalName(Cow::Owned(self.0.into_owned()))
    }
}

impl core::fmt::Display for EscapedLocalName<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The raw characters a local name contributes to the expanded IRI,
/// after the syntax's escapes are removed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IriSuffix<'a>(Cow<'a, str>);

impl<'a> IriSuffix<'a> {
    pub(crate) fn new(text: Cow<'a, str>) -> Self {
        Self(text)
    }

    /// The raw suffix.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl core::fmt::Display for IriSuffix<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}
