//! SPARQL 1.1 / Turtle `PN_LOCAL`:
//!
//! ```text
//! PN_LOCAL ::= (PN_CHARS_U | ':' | [0-9] | PLX)
//!              ((PN_CHARS | '.' | ':' | PLX)* (PN_CHARS | ':' | PLX))?
//! PLX      ::= PERCENT | PN_LOCAL_ESC
//! ```

use std::borrow::Cow;

use super::{LocalGrammar, LocalNameError};
use crate::ascii_class::AsciiClass;
use crate::chars::CharClass;

/// The `PN_LOCAL` production with `PLX`.
pub(super) struct PnLocal;

/// How one raw character is written.
enum Emit {
    Plain,
    Escaped,
}

impl PnLocal {
    const GRAMMAR: LocalGrammar = LocalGrammar::PnLocal;

    pub(super) fn validate(lexical: &str) -> Result<(), LocalNameError> {
        if lexical.is_ascii() {
            Self::validate_ascii(lexical.as_bytes())
        } else {
            Self::validate_unicode(lexical)
        }
    }

    /// The byte-table path for an all-ASCII local name; the same verdict as
    /// [`Self::validate_unicode`].
    fn validate_ascii(bytes: &[u8]) -> Result<(), LocalNameError> {
        let mut at = 0;
        let mut last_dot = false;
        while let Some(&byte) = bytes.get(at) {
            last_dot = false;
            at += match byte {
                b'\\' => {
                    let escapable = bytes
                        .get(at + 1)
                        .is_some_and(|&next| CharClass::is_local_escapable(char::from(next)));
                    if !escapable {
                        return Err(LocalNameError::InvalidEscape { position: at });
                    }
                    2
                }
                b'%' if CharClass::is_percent_at(bytes, at) => 3,
                b'.' if at > 0 => {
                    last_dot = true;
                    1
                }
                _ if Self::is_plain_ascii(byte, at == 0) => 1,
                _ => return Err(Self::invalid(at, char::from(byte))),
            };
        }
        if last_dot {
            return Err(Self::invalid(bytes.len() - 1, '.'));
        }
        Ok(())
    }

    fn is_plain_ascii(byte: u8, first: bool) -> bool {
        let class = AsciiClass::of(byte);
        byte == b':' || class.is_start() || class.is_digit() || (!first && class.is_name())
    }

    /// The reference check, one Unicode character at a time.
    pub(super) fn validate_unicode(lexical: &str) -> Result<(), LocalNameError> {
        let bytes = lexical.as_bytes();
        let mut iter = lexical.char_indices();
        let mut first = true;
        let mut last_dot = false;
        while let Some((at, c)) = iter.next() {
            last_dot = false;
            if c == '\\' {
                match iter.next() {
                    Some((_, e)) if CharClass::is_local_escapable(e) => {}
                    _ => return Err(LocalNameError::InvalidEscape { position: at }),
                }
            } else if c == '%' {
                if !CharClass::is_percent_at(bytes, at) {
                    return Err(Self::invalid(at, c));
                }
                iter.next();
                iter.next();
            } else if c == '.' && !first {
                last_dot = true;
            } else if !Self::is_plain(c, first) {
                return Err(Self::invalid(at, c));
            }
            first = false;
        }
        if last_dot {
            return Err(Self::invalid(lexical.len() - 1, '.'));
        }
        Ok(())
    }

    pub(super) fn escape(suffix: &str) -> Result<Cow<'_, str>, LocalNameError> {
        let bytes = suffix.as_bytes();
        let mut out = String::new();
        let mut copied = 0;
        for (at, c) in suffix.char_indices() {
            let first = at == 0;
            let last = at + c.len_utf8() == suffix.len();
            match Self::emit(c, bytes, at, first, last) {
                Some(Emit::Plain) => {}
                Some(Emit::Escaped) => {
                    out.push_str(&suffix[copied..at]);
                    out.push('\\');
                    copied = at;
                }
                None => return Err(Self::invalid(at, c)),
            }
        }
        if out.is_empty() {
            return Ok(Cow::Borrowed(suffix));
        }
        out.push_str(&suffix[copied..]);
        Ok(Cow::Owned(out))
    }

    /// Strip backslashes from an already validated lexical form.
    pub(super) fn unescape_valid(lexical: &str) -> Cow<'_, str> {
        if !lexical.contains('\\') {
            return Cow::Borrowed(lexical);
        }
        let mut out = String::with_capacity(lexical.len());
        let mut escaped = false;
        for c in lexical.chars() {
            if c == '\\' && !escaped {
                escaped = true;
            } else {
                out.push(c);
                escaped = false;
            }
        }
        Cow::Owned(out)
    }

    fn emit(c: char, bytes: &[u8], at: usize, first: bool, last: bool) -> Option<Emit> {
        if c == '%' {
            return Some(if CharClass::is_percent_at(bytes, at) {
                Emit::Plain
            } else {
                Emit::Escaped
            });
        }
        if c == '.' {
            return Some(if first || last {
                Emit::Escaped
            } else {
                Emit::Plain
            });
        }
        if Self::is_plain(c, first) {
            return Some(Emit::Plain);
        }
        CharClass::is_local_escapable(c).then_some(Emit::Escaped)
    }

    fn is_plain(c: char, first: bool) -> bool {
        if c == ':' || c.is_ascii_digit() || CharClass::is_base_or_underscore(c) {
            return true;
        }
        !first && CharClass::is_name_char(c)
    }

    fn invalid(position: usize, character: char) -> LocalNameError {
        LocalNameError::InvalidCharacter {
            grammar: Self::GRAMMAR,
            position,
            character,
        }
    }
}
