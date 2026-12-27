//! [`NamespacesTable`] — a parsed `.namespaces` text.

use core::fmt;
use core::num::NonZeroUsize;
use core::str::FromStr;
use std::collections::BTreeMap;

use iri_rfc3987::Iri;

use super::context::LocalContext;
use super::error::{NamespacesEditError, NamespacesError, NamespacesErrorKind};
use super::line::Line;
use crate::prefix_label::PrefixLabel;
use crate::prefix_map::PrefixBinding;

/// The prefix table of a project, in the `.namespaces` text format.
///
/// | Line | Meaning |
/// | --- | --- |
/// | `acme https://data.acme.org/ns/` | a prefix and its namespace, separated by spaces or tabs |
/// | `# text` | a comment; the `#` is the first character of the line |
/// | `!vendor/**` | a path-exclusion pattern, kept as text; matching it is the tool's job |
/// | `@context https://www.w3.org/ns/credentials/v2 contexts/v2.jsonld` | a JSON-LD context and the file with a local copy of it; the file is the rest of the line |
/// | *(only spaces and tabs)* | ignored |
///
/// Reading (`str::parse`) and writing (`to_string`) work on text and do no
/// I/O. A table that was not changed is written byte for byte as it was
/// read, comments, spacing and line endings included.
///
/// Lines end in `\n` or `\r\n`. The empty prefix cannot be written. Two
/// lines that give one prefix to different namespaces, or one context to
/// different files, are an error that names both lines; a line may be repeated, and a namespace may have several
/// prefixes.
///
/// ```
/// use iri_namespace::NamespacesTable;
///
/// let text = "# our own\nacme  https://data.acme.org/ns/\n\n!vendor/**\n";
/// let table: NamespacesTable = text.parse()?;
/// assert_eq!(table.bindings().count(), 1);
/// assert!(table.exclusions().eq(["vendor/**"]));
/// assert_eq!(table.to_string(), text);
///
/// let error = "acme https://data.acme.org/ns/\nshop\n".parse::<NamespacesTable>().unwrap_err();
/// assert_eq!(error.to_string(), "line 2: the prefix has no namespace");
/// # Ok::<(), iri_namespace::NamespacesError>(())
/// ```
#[derive(Debug, Clone, Default)]
pub struct NamespacesTable {
    // bounded: the lines of the text the caller holds.
    lines: Vec<Line>,
}

impl NamespacesTable {
    /// The prefixes, in line order.
    pub fn bindings(&self) -> impl Iterator<Item = &PrefixBinding> {
        self.lines.iter().filter_map(Line::binding)
    }

    /// The path-exclusion patterns, in line order, without their `!`.
    pub fn exclusions(&self) -> impl Iterator<Item = &str> {
        self.lines.iter().filter_map(Line::exclusion)
    }

    /// The JSON-LD contexts that have a local copy, in line order.
    pub fn contexts(&self) -> impl Iterator<Item = &LocalContext> {
        self.lines.iter().filter_map(Line::context)
    }

    /// Add a line for `label` at the end. It gets the line ending of the
    /// first line, or `\n`.
    ///
    /// # Errors
    ///
    /// [`NamespacesEditError`] if a line cannot hold the label or the table
    /// already has it.
    pub fn insert(
        &mut self,
        label: PrefixLabel<String>,
        namespace: Iri<String>,
    ) -> Result<(), NamespacesEditError> {
        if label.is_default() || !label.is_pn_prefix() {
            return Err(NamespacesEditError::UnwritablePrefix { label });
        }
        if let Some(line) = self.line_of(&label) {
            return Err(NamespacesEditError::DuplicatePrefix { label, line });
        }
        let ending = self.lines.first().and_then(Line::ending).unwrap_or("\n");
        let ending = ending.to_owned();
        if let Some(last) = self.lines.last_mut() {
            last.terminate(&ending);
        }
        let binding = PrefixBinding::new(label, namespace);
        self.lines.push(Line::of_binding(binding, &ending));
        Ok(())
    }

    fn line_of(&self, label: &PrefixLabel<String>) -> Option<NonZeroUsize> {
        let at = self
            .lines
            .iter()
            .position(|line| line.binding().is_some_and(|b| b.label() == label))?;
        NonZeroUsize::new(at + 1)
    }

    /// Every prefix stands for one namespace.
    fn check_conflicts(&self) -> Result<(), NamespacesError> {
        // bounded: one reference per line of the text.
        let mut first: BTreeMap<&str, (NonZeroUsize, &PrefixBinding)> = BTreeMap::new();
        for (at, line) in self.lines.iter().enumerate() {
            let Some(binding) = line.binding() else {
                continue;
            };
            let number = NonZeroUsize::MIN.saturating_add(at);
            let label = binding.label().as_str();
            let (first_line, earlier) = *first.entry(label).or_insert((number, binding));
            if earlier.namespace().as_str() != binding.namespace().as_str() {
                let kind = NamespacesErrorKind::ConflictingPrefix {
                    prefix: binding.label().clone(),
                    namespace: binding.namespace().as_str().to_owned(),
                    first_line,
                    first_namespace: earlier.namespace().as_str().to_owned(),
                };
                return Err(NamespacesError::new(number, kind));
            }
        }
        Ok(())
    }

    /// Every context has one file.
    fn check_contexts(&self) -> Result<(), NamespacesError> {
        // bounded: one reference per line of the text.
        let mut first: BTreeMap<&str, (NonZeroUsize, &LocalContext)> = BTreeMap::new();
        for (at, line) in self.lines.iter().enumerate() {
            let Some(context) = line.context() else {
                continue;
            };
            let number = NonZeroUsize::MIN.saturating_add(at);
            let iri = context.iri().as_str();
            let (first_line, earlier) = *first.entry(iri).or_insert((number, context));
            if earlier != context {
                let kind = NamespacesErrorKind::ConflictingContext {
                    context: Box::new(context.clone()),
                    first_line,
                    first_file: earlier.file().to_owned(),
                };
                return Err(NamespacesError::new(number, kind));
            }
        }
        Ok(())
    }

    /// Take out every line for `label`, and tell whether there was one.
    pub fn remove(&mut self, label: &str) -> bool {
        let before = self.lines.len();
        self.lines
            .retain(|line| line.binding().is_none_or(|b| b.label().as_str() != label));
        self.lines.len() < before
    }
}

impl FromStr for NamespacesTable {
    type Err = NamespacesError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.starts_with('\u{FEFF}') {
            let kind = NamespacesErrorKind::ByteOrderMark;
            return Err(NamespacesError::new(NonZeroUsize::MIN, kind));
        }
        let mut lines = Vec::new();
        for (at, line) in text.split_inclusive('\n').enumerate() {
            let number = NonZeroUsize::MIN.saturating_add(at);
            lines.push(Line::parse(line).map_err(|kind| NamespacesError::new(number, kind))?);
        }
        let table = Self { lines };
        table.check_conflicts()?;
        table.check_contexts()?;
        Ok(table)
    }
}

impl fmt::Display for NamespacesTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.lines
            .iter()
            .try_for_each(|line| f.write_str(line.text()))
    }
}
