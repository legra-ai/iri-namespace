//! One lexical unit of a name: a character, a `.`, or a `PLX` escape.

use super::production::NameProduction;
use crate::chars::CharClass;

/// What the bytes at one position are, for a production.
pub(super) enum Unit {
    /// A name unit of this many bytes.
    Name(usize),
    /// A `.` that is only part of the name if a name unit follows.
    Dot,
    /// The window ends here.
    End,
    /// The window ends inside a UTF-8 scalar or an escape.
    Truncated,
    /// These bytes cannot continue the name.
    Stop,
}

impl Unit {
    pub(super) fn read(production: NameProduction, window: &[u8], at: usize) -> Self {
        let Some(&byte) = window.get(at) else {
            return Self::End;
        };
        let first = at == 0;
        if byte.is_ascii() {
            return match byte {
                b'.' if !first => Self::Dot,
                b':' if production.has_plx() => Self::Name(1),
                b'%' if production.has_plx() => Self::percent(window, at),
                b'\\' if production.has_plx() => Self::escape(window, at),
                _ if production.accepts_ascii(byte, first) => Self::Name(1),
                _ => Self::Stop,
            };
        }
        match Self::scalar(window, at) {
            Ok(Some((c, width))) => {
                let accepted = if first {
                    production.accepts_first(c)
                } else {
                    CharClass::is_name_char(c)
                };
                if accepted {
                    Self::Name(width)
                } else {
                    Self::Stop
                }
            }
            Ok(None) => Self::Truncated,
            Err(()) => Self::Stop,
        }
    }

    /// `PERCENT ::= '%' HEX HEX`.
    fn percent(window: &[u8], at: usize) -> Self {
        for offset in 1..=2 {
            match window.get(at + offset) {
                None => return Self::Truncated,
                Some(byte) if byte.is_ascii_hexdigit() => {}
                Some(_) => return Self::Stop,
            }
        }
        Self::Name(3)
    }

    /// `PN_LOCAL_ESC ::= '\' [_~.!$&'()*+,;=/?#@%-]`.
    fn escape(window: &[u8], at: usize) -> Self {
        match window.get(at + 1) {
            None => Self::Truncated,
            Some(&next) if CharClass::is_local_escapable(char::from(next)) => Self::Name(2),
            Some(_) => Self::Stop,
        }
    }

    /// Decode the non-ASCII scalar at `at`: `Ok(None)` when the window
    /// ends inside it, `Err` when the bytes are not UTF-8.
    fn scalar(window: &[u8], at: usize) -> Result<Option<(char, usize)>, ()> {
        let width = match window[at] {
            0xC2..=0xDF => 2,
            0xE0..=0xEF => 3,
            0xF0..=0xF4 => 4,
            _ => return Err(()),
        };
        let Some(bytes) = window.get(at..at + width) else {
            let tail = &window[at + 1..];
            return if tail.iter().all(|&byte| byte & 0xC0 == 0x80) {
                Ok(None)
            } else {
                Err(())
            };
        };
        let text = core::str::from_utf8(bytes).map_err(|_| ())?;
        let c = text.chars().next().ok_or(())?;
        Ok(Some((c, width)))
    }
}
