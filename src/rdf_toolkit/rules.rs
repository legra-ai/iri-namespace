//! rdf-toolkit's own splitting rules, including their peculiarities.

use core::cmp::Ordering;

use crate::chars::CharClass;

/// The rules, which count characters as Java does: in UTF-16 code units.
pub(super) struct Rules;

impl Rules {
    /// Whether rdf-toolkit takes `text` as a local part.
    ///
    /// It wants Turtle name characters, colon, dot and backslash included,
    /// but never looks at the second character. A character outside the
    /// Basic Multilingual Plane is two characters to it, and neither is a
    /// name character.
    pub(super) fn is_local_part(text: &str) -> bool {
        !text.is_empty()
            && text
                .encode_utf16()
                .enumerate()
                .all(|(at, unit)| at == 1 || Self::is_name_unit(unit))
    }

    fn is_name_unit(unit: u16) -> bool {
        char::from_u32(u32::from(unit))
            .is_some_and(|c| matches!(c, '.' | '\\' | ':') || CharClass::is_name_char(c))
    }

    /// The local name that rdf-toolkit writes for a subject, whatever its
    /// prefix: the rest after the first `#`, else after the last `/`, else
    /// after the last `:`.
    pub(super) fn subject_local(iri: &str) -> &str {
        let split = iri
            .find('#')
            .or_else(|| iri.rfind('/'))
            .or_else(|| iri.rfind(':'))
            .map_or(0, |at| at + 1);
        &iri[split..]
    }

    /// The order of Java strings: by UTF-16 code unit.
    pub(super) fn compare(left: &str, right: &str) -> Ordering {
        left.encode_utf16().cmp(right.encode_utf16())
    }

    /// The length of a Java string.
    pub(super) fn length(text: &str) -> usize {
        text.encode_utf16().count()
    }
}
