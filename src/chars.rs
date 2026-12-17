//! [`CharClass`] — character classes shared by the W3C name grammars.
//!
//! Turtle/SPARQL `PN_CHARS_BASE` and XML `NameStartChar` (minus `:` and
//! `_`) are the same set of code-point ranges, so both grammars share
//! [`CharClass::is_base`].

use crate::ascii_class::AsciiClass;

/// Character-class predicates for the W3C name productions. ASCII
/// characters are answered from [`AsciiClass`]'s byte table; only other
/// characters reach the Unicode range checks.
pub struct CharClass;

impl CharClass {
    /// `PN_CHARS_BASE` (Turtle, SPARQL) = XML `NameStartChar` minus `:`/`_`.
    #[must_use]
    pub fn is_base(c: char) -> bool {
        matches!(c,
            'A'..='Z'
            | 'a'..='z'
            | '\u{C0}'..='\u{D6}'
            | '\u{D8}'..='\u{F6}'
            | '\u{F8}'..='\u{2FF}'
            | '\u{370}'..='\u{37D}'
            | '\u{37F}'..='\u{1FFF}'
            | '\u{200C}'..='\u{200D}'
            | '\u{2070}'..='\u{218F}'
            | '\u{2C00}'..='\u{2FEF}'
            | '\u{3001}'..='\u{D7FF}'
            | '\u{F900}'..='\u{FDCF}'
            | '\u{FDF0}'..='\u{FFFD}'
            | '\u{10000}'..='\u{EFFFF}')
    }

    /// `PN_CHARS_U` = `PN_CHARS_BASE | '_'`; also XML `NCName` start.
    #[must_use]
    pub fn is_base_or_underscore(c: char) -> bool {
        if let Some(class) = AsciiClass::of_char(c) {
            return class.is_start();
        }
        Self::is_base(c)
    }

    /// `PN_CHARS` = XML `NameChar` minus `:` and `.`.
    #[must_use]
    pub fn is_name_char(c: char) -> bool {
        if let Some(class) = AsciiClass::of_char(c) {
            return class.is_name();
        }
        Self::is_base(c)
            || matches!(c,
                '-' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}')
    }

    /// XML `NameChar` minus `:` (the `NCName` continuation set).
    pub(crate) fn is_ncname_char(c: char) -> bool {
        c == '.' || Self::is_name_char(c)
    }

    /// The characters `PN_LOCAL_ESC` allows behind a backslash.
    #[must_use]
    pub fn is_local_escapable(c: char) -> bool {
        matches!(
            c,
            '_' | '~'
                | '.'
                | '-'
                | '!'
                | '$'
                | '&'
                | '\''
                | '('
                | ')'
                | '*'
                | '+'
                | ','
                | ';'
                | '='
                | '/'
                | '?'
                | '#'
                | '@'
                | '%'
        )
    }

    /// RFC 3986 `gen-delims` (JSON-LD 1.1 §4.4 prefix eligibility).
    pub(crate) fn is_gen_delim(c: char) -> bool {
        matches!(c, ':' | '/' | '?' | '#' | '[' | ']' | '@')
    }

    /// Whether `s` is a Unicode XML `NCName`.
    pub(crate) fn is_ncname(s: &str) -> bool {
        let mut chars = s.chars();
        chars.next().is_some_and(Self::is_base_or_underscore) && chars.all(Self::is_ncname_char)
    }

    /// Whether `bytes[at..]` starts with a `PERCENT` (`%` HEX HEX).
    pub(crate) fn is_percent_at(bytes: &[u8], at: usize) -> bool {
        bytes.get(at) == Some(&b'%')
            && bytes.get(at + 1).is_some_and(u8::is_ascii_hexdigit)
            && bytes.get(at + 2).is_some_and(u8::is_ascii_hexdigit)
    }
}
