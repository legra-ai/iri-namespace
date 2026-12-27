//! [`Line`] — one line of a `.namespaces` text.

use iri_rfc3987::{Iri, IriRef};

use super::context::LocalContext;
use super::error::NamespacesErrorKind;
use crate::prefix_label::PrefixLabel;
use crate::prefix_map::PrefixBinding;

/// What a line says.
#[derive(Debug, Clone)]
pub(super) enum Content {
    /// A comment or a blank line.
    Remark,
    /// A path-exclusion pattern: the line without its `!`.
    Exclusion,
    /// A JSON-LD context and its local copy.
    Context(LocalContext),
    /// A prefix and its namespace.
    Binding(PrefixBinding),
}

/// A line with its exact text, line ending included.
#[derive(Debug, Clone)]
pub(super) struct Line {
    text: String,
    content: Content,
}

impl Line {
    /// White space between the words of a line.
    const BLANKS: [char; 2] = [' ', '\t'];

    /// Read `text`, one line with its line ending.
    pub(super) fn parse(text: &str) -> Result<Self, NamespacesErrorKind> {
        let content = Self::content(Self::without_ending(text))?;
        Ok(Self {
            text: text.to_owned(),
            content,
        })
    }

    /// A new line for `binding`, ending in `ending`.
    pub(super) fn of_binding(binding: PrefixBinding, ending: &str) -> Self {
        let (label, namespace) = (binding.label(), binding.namespace().as_str());
        Self {
            text: format!("{label} {namespace}{ending}"),
            content: Content::Binding(binding),
        }
    }

    fn without_ending(text: &str) -> &str {
        text.strip_suffix('\n')
            .map_or(text, |line| line.strip_suffix('\r').unwrap_or(line))
    }

    fn content(line: &str) -> Result<Content, NamespacesErrorKind> {
        if line.starts_with('#') {
            return Ok(Content::Remark);
        }
        if let Some(pattern) = line.strip_prefix('!') {
            return if pattern.trim_matches(Self::BLANKS).is_empty() {
                Err(NamespacesErrorKind::EmptyExclusion)
            } else {
                Ok(Content::Exclusion)
            };
        }
        let mut words = line.split(Self::BLANKS).filter(|word| !word.is_empty());
        let Some(prefix) = words.next() else {
            return Ok(Content::Remark);
        };
        if prefix == LocalContext::KEYWORD {
            let rest = line.trim_start_matches(Self::BLANKS);
            return LocalContext::parse(&rest[prefix.len()..]).map(Content::Context);
        }
        let label = PrefixLabel::try_new(prefix.to_owned())
            .ok()
            .filter(PrefixLabel::is_pn_prefix)
            .ok_or_else(|| NamespacesErrorKind::InvalidPrefix {
                text: prefix.to_owned(),
            })?;
        let namespace = words.next().ok_or(NamespacesErrorKind::MissingNamespace)?;
        let namespace = Iri::parse_owned(namespace.to_owned())
            .map_err(|(error, text)| NamespacesErrorKind::InvalidNamespace { text, error })?;
        if let Some(text) = words.next() {
            return Err(NamespacesErrorKind::TrailingText {
                text: text.to_owned(),
            });
        }
        Ok(Content::Binding(PrefixBinding::new(
            label,
            IriRef::from(namespace),
        )))
    }

    pub(super) fn text(&self) -> &str {
        &self.text
    }

    pub(super) fn binding(&self) -> Option<&PrefixBinding> {
        match &self.content {
            Content::Binding(binding) => Some(binding),
            _ => None,
        }
    }

    pub(super) const fn context(&self) -> Option<&LocalContext> {
        match &self.content {
            Content::Context(context) => Some(context),
            _ => None,
        }
    }

    pub(super) fn exclusion(&self) -> Option<&str> {
        match self.content {
            Content::Exclusion => Self::without_ending(&self.text).strip_prefix('!'),
            _ => None,
        }
    }

    /// The line ending, if the line has one.
    pub(super) fn ending(&self) -> Option<&str> {
        let ending = &self.text[Self::without_ending(&self.text).len()..];
        (!ending.is_empty()).then_some(ending)
    }

    /// End a line that has no line ending with `ending`.
    pub(super) fn terminate(&mut self, ending: &str) {
        if self.ending().is_none() {
            self.text.push_str(ending);
        }
    }
}
