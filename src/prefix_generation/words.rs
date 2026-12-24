//! [`Word`] — one segment of a namespace, as a part of a label.

use super::rules::PrefixRules;
use crate::chars::CharClass;

/// The characters of a segment that a prefix may hold, in lower case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Word {
    text: String,
    is_meaningful: bool,
}

impl Word {
    pub(super) fn of(segment: &str) -> Self {
        let text = Self::legal_text(segment);
        let is_meaningful = text.chars().any(CharClass::is_base)
            && !PrefixRules::GENERIC_SEGMENTS.contains(&text.as_str())
            && !Self::is_version_or_date(&text);
        Self {
            text,
            is_meaningful,
        }
    }

    pub(super) const fn is_meaningful(&self) -> bool {
        self.is_meaningful
    }

    /// The text, unless nothing legal was in the segment.
    pub(super) fn into_text(self) -> Option<String> {
        (!self.text.is_empty()).then_some(self.text)
    }

    fn legal_text(segment: &str) -> String {
        let bytes = segment.as_bytes();
        let mut text = String::with_capacity(segment.len());
        let mut resume = 0;
        for (at, c) in segment.char_indices() {
            if at < resume {
                continue;
            }
            if CharClass::is_percent_at(bytes, at) {
                resume = at + 3;
                continue;
            }
            text.extend(c.to_lowercase().filter(|&c| CharClass::is_ncname_char(c)));
        }
        text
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
