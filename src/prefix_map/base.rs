//! [`BaseIri`] — a base IRI with precomputed relativization cut points.

use iri_rfc3987::Iri;

/// A base IRI ready to relativize IRIs against.
///
/// Only two conservative forms are produced, both of which resolve back
/// to the original IRI under RFC 3986 §5.2:
/// - `#fragment` when the IRI is the base document plus a fragment;
/// - a path suffix below the base's last `/`, when its first segment has
///   no `:` and neither it nor the path of the base up to there has a dot
///   segment, as `.` and `..` or percent-encoded: resolution removes those.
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
        !first_has_colon && !segments.any(Self::is_dot_segment)
    }

    /// Whether resolution takes `segment` as `.` or `..`.
    fn is_dot_segment(segment: &str) -> bool {
        let mut rest = segment;
        let mut dots = 0;
        while let Some(after) = rest
            .strip_prefix('.')
            .or_else(|| rest.strip_prefix("%2E"))
            .or_else(|| rest.strip_prefix("%2e"))
        {
            rest = after;
            dots += 1;
        }
        rest.is_empty() && matches!(dots, 1 | 2)
    }

    /// Byte offset just after the last `/` of the path (before any query).
    /// `None` if nothing below it has a relative reference that resolves
    /// back.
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
        let path = &document[path_start..path_end];
        let directory = &path[..=path.rfind('/')?];
        // Nothing but a fragment resolves against a base such as `urn:a/b`.
        (directory.starts_with('/') && !directory.split('/').any(Self::is_dot_segment))
            .then_some(path_start + directory.len())
    }
}
