//! [`BaseIri`] — a base IRI with precomputed relativization cut points.

use iri_rfc3987::Iri;

/// A base IRI ready to relativize IRIs against.
///
/// Only two conservative forms are produced, both of which resolve back
/// to the original IRI under RFC 3986 §5.2:
/// - `#fragment` when the IRI is the base document plus a fragment;
/// - a path suffix below the base's last `/`, when its first segment has
///   no `:` and no segment is `.` or `..`.
#[derive(Debug, Clone)]
pub struct BaseIri {
    iri: Iri<String>,
    document: Iri<String>,
    directory_end: Option<usize>,
}

impl BaseIri {
    /// Precompute the cut points of `iri`.
    ///
    /// # Panics
    ///
    /// Never: removing the fragment of a valid IRI leaves a valid IRI.
    #[must_use]
    pub fn new(iri: Iri<String>) -> Self {
        let text = iri.as_str();
        let document_end = text.find('#').unwrap_or(text.len());
        let directory_end = Self::directory_end(&text[..document_end]);
        let document = Iri::parse_owned(text[..document_end].to_owned())
            .expect("an IRI without its fragment is a valid IRI");
        Self {
            iri,
            document,
            directory_end,
        }
    }

    /// The base IRI.
    #[must_use]
    pub fn iri(&self) -> &Iri<String> {
        &self.iri
    }

    /// The base IRI without its fragment, used for resolution.
    #[must_use]
    pub fn document(&self) -> &Iri<String> {
        &self.document
    }

    /// The relative reference for `target`, if one of the safe forms
    /// applies.
    #[must_use]
    pub fn relativize<'a>(&self, target: &'a str) -> Option<&'a str> {
        let document = self.document.as_str();
        if let Some(rest) = target.strip_prefix(document)
            && rest.starts_with('#')
        {
            return Some(rest);
        }
        let directory = &self.iri.as_str()[..self.directory_end?];
        let rest = target.strip_prefix(directory)?;
        Self::is_safe_path_suffix(rest).then_some(rest)
    }

    fn is_safe_path_suffix(rest: &str) -> bool {
        if rest.is_empty() || rest.starts_with(['/', '?', '#']) {
            return false;
        }
        let path_end = rest.find(['?', '#']).unwrap_or(rest.len());
        let mut segments = rest[..path_end].split('/');
        let first_has_colon = segments.clone().next().is_some_and(|s| s.contains(':'));
        !first_has_colon && !segments.any(|s| s == "." || s == "..")
    }

    /// Byte offset just after the last `/` of the path (before any query).
    fn directory_end(document: &str) -> Option<usize> {
        let after_scheme = document.find(':')? + 1;
        let hier = &document[after_scheme..];
        let path_start = if let Some(authority) = hier.strip_prefix("//") {
            after_scheme + 2 + authority.find(['/', '?']).unwrap_or(authority.len())
        } else {
            after_scheme
        };
        let path_end = document[path_start..]
            .find('?')
            .map_or(document.len(), |q| path_start + q);
        document[path_start..path_end]
            .rfind('/')
            .map(|slash| path_start + slash + 1)
    }
}
