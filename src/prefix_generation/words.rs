//! [`Word`] — one segment of a namespace, as a part of a label.

use super::rules::PrefixRules;
use crate::chars::CharClass;

/// The characters of a segment that a prefix may hold, in lower case, with a
/// hyphen between the words of a name in mixed case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Word {
    text: String,
    is_meaningful: bool,
}

impl Word {
    pub(super) fn of(segment: &str) -> Self {
        let letters = Self::legal_letters(segment);
        let plain = Self::lower(&letters);
        // `2024Q1` is one word.
        let is_version_or_date = Self::is_version_or_date(&plain);
        let is_meaningful = plain.chars().any(CharClass::is_base)
            && !PrefixRules::GENERIC_SEGMENTS.contains(&plain.as_str())
            && !is_version_or_date;
        let text = if is_version_or_date {
            plain
        } else {
            Self::hyphenated(&letters)
        };
        Self {
            text,
            is_meaningful,
        }
    }

    /// A part of a host name, in which letter case means nothing.
    pub(super) fn of_host(label: &str) -> Self {
        Self::of(&label.to_lowercase())
    }

    pub(super) const fn is_meaningful(&self) -> bool {
        self.is_meaningful
    }

    /// The text, unless nothing legal was in the segment.
    pub(super) fn into_text(self) -> Option<String> {
        (!self.text.is_empty()).then_some(self.text)
    }

    /// The characters that a label may hold, in their own letter case.
    fn legal_letters(segment: &str) -> Vec<char> {
        let bytes = segment.as_bytes();
        // bounded: the characters of one segment.
        let mut letters = Vec::with_capacity(segment.len());
        let mut resume = 0;
        for (at, c) in segment.char_indices() {
            if at < resume {
                continue;
            }
            if CharClass::is_percent_at(bytes, at) {
                resume = at + 3;
                continue;
            }
            if c.to_lowercase().any(CharClass::is_ncname_char) {
                letters.push(c);
            }
        }
        letters
    }

    fn lower(letters: &[char]) -> String {
        letters
            .iter()
            .flat_map(|c| c.to_lowercase())
            .filter(|&c| CharClass::is_ncname_char(c))
            .collect()
    }

    fn hyphenated(letters: &[char]) -> String {
        let mut text = String::with_capacity(letters.len());
        let mut start = 0;
        for at in 1..letters.len() {
            if Self::starts_word(letters, at) {
                text.push_str(&Self::lower(&letters[start..at]));
                text.push('-');
                start = at;
            }
        }
        text.push_str(&Self::lower(&letters[start..]));
        text
    }

    /// Whether a word of a name in mixed case starts at `at`: a capital
    /// after a small letter or a digit, or the last capital of a run that a
    /// small letter follows, except the `s` of a plural (`APIs`).
    fn starts_word(letters: &[char], at: usize) -> bool {
        let (before, here) = (letters[at - 1], letters[at]);
        if !here.is_uppercase() {
            return false;
        }
        if before.is_lowercase() || before.is_numeric() {
            return true;
        }
        let is_small = |at: usize| letters.get(at).is_some_and(|c| c.is_lowercase());
        let is_plural = letters.get(at + 1) == Some(&'s') && !is_small(at + 2);
        before.is_uppercase() && is_small(at + 1) && !is_plural
    }

    /// `v2`, `1.0`, `2024`, `20240101`, `2024-01-01`, `2024q1`.
    fn is_version_or_date(text: &str) -> bool {
        let number = text.strip_prefix('v').unwrap_or(text);
        number.split(['.', '-', '_']).all(Self::is_digits) || Self::is_quarter(text)
    }

    fn is_digits(text: &str) -> bool {
        !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
    }

    fn is_quarter(text: &str) -> bool {
        text.split_once('q').is_some_and(|(year, quarter)| {
            year.len() == 4 && Self::is_digits(year) && matches!(quarter, "1" | "2" | "3" | "4")
        })
    }
}
