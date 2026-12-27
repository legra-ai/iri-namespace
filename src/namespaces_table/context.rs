//! [`LocalContext`] — a local copy of a remote JSON-LD context.

use iri_rfc3987::Iri;

use super::error::NamespacesErrorKind;

/// A JSON-LD context that the project has a copy of, so that no tool has to
/// fetch it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalContext {
    iri: Iri<String>,
    file: String,
}

impl LocalContext {
    /// The first word of its line.
    pub(super) const KEYWORD: &'static str = "@context";

    /// Read what follows the first word of the line.
    pub(super) fn parse(rest: &str) -> Result<Self, NamespacesErrorKind> {
        const BLANKS: [char; 2] = [' ', '\t'];
        let rest = rest.trim_matches(BLANKS);
        if rest.is_empty() {
            return Err(NamespacesErrorKind::MissingContext);
        }
        let (iri, file) = rest.split_once(BLANKS).unwrap_or((rest, ""));
        let iri = Iri::parse_owned(iri.to_owned())
            .map_err(|(error, text)| NamespacesErrorKind::InvalidContext { text, error })?;
        let file = file.trim_start_matches(BLANKS);
        if file.is_empty() {
            return Err(NamespacesErrorKind::MissingContextFile);
        }
        Ok(Self {
            iri,
            file: file.to_owned(),
        })
    }

    /// The IRI that documents use for the context.
    #[must_use]
    pub const fn iri(&self) -> &Iri<String> {
        &self.iri
    }

    /// The path of the copy, as the line has it. The tool decides what it is
    /// relative to.
    #[must_use]
    pub fn file(&self) -> &str {
        &self.file
    }
}
