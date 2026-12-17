//! [`NameProduction`] and its scan result [`NameScan`].

use super::unit::Unit;
use crate::ascii_class::AsciiClass;
use crate::chars::CharClass;

/// A name production that a lexer scans from a byte window.
///
/// | Variant | Production |
/// | --- | --- |
/// | `PnPrefix` | `PN_CHARS_BASE ((PN_CHARS \| '.')* PN_CHARS)?` |
/// | `PnLocal` | SPARQL 1.1 / Turtle `PN_LOCAL`, with `PLX` escapes |
/// | `PnLocalSparql10` | SPARQL 1.0 `PN_LOCAL` = the `BLANK_NODE_LABEL` body: `(PN_CHARS_U \| [0-9]) ((PN_CHARS \| '.')* PN_CHARS)?` |
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NameProduction {
    /// `PN_PREFIX`: the label before the colon of a prefixed name.
    PnPrefix,
    /// SPARQL 1.1 / Turtle `PN_LOCAL`, including `PERCENT` and
    /// `PN_LOCAL_ESC`.
    PnLocal,
    /// SPARQL 1.0 `PN_LOCAL` (OWL 2 `abbreviatedIRI` local names), which
    /// is also the body of a `BLANK_NODE_LABEL`.
    PnLocalSparql10,
}

/// The result of [`NameProduction::scan`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NameScan {
    length: usize,
    stop: usize,
    open: bool,
}

impl NameScan {
    /// Byte length of the longest window prefix that is a complete name.
    /// Trailing `.` characters are never part of it. Those bytes are whole
    /// UTF-8 scalars.
    #[must_use]
    pub const fn length(self) -> usize {
        self.length
    }

    /// Whether no name was found.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.length == 0
    }

    /// Whether the window ended inside the production — at its end, in a
    /// run of `.`, or inside a UTF-8 scalar or an escape — so that more
    /// bytes could extend the name. A lexer reading partial input asks for
    /// more bytes when this holds.
    #[must_use]
    pub const fn is_open(self) -> bool {
        self.open
    }

    /// Byte offset where scanning stopped: the first byte that cannot
    /// continue the name, or the start of an incomplete unit.
    #[must_use]
    pub const fn stop(self) -> usize {
        self.stop
    }
}

impl NameProduction {
    /// Scan `window` from its first byte.
    #[must_use]
    pub fn scan(self, window: &[u8]) -> NameScan {
        let mut at = 0;
        let mut length = 0;
        loop {
            if at > 0 {
                (at, length) = Self::ascii_tail(window, at, length);
            }
            let (stop, open) = match Unit::read(self, window, at) {
                Unit::Name(width) => {
                    at += width;
                    length = at;
                    continue;
                }
                Unit::Dot => {
                    at += 1;
                    continue;
                }
                Unit::End | Unit::Truncated => (at, true),
                Unit::Stop => (at, false),
            };
            return NameScan { length, stop, open };
        }
    }

    /// Consume a run of ASCII name characters and dots after the head,
    /// the common case, without the per-unit dispatch.
    #[inline]
    fn ascii_tail(window: &[u8], mut at: usize, mut length: usize) -> (usize, usize) {
        while let Some(&byte) = window.get(at) {
            if byte.is_ascii() && AsciiClass::of(byte).is_name() {
                at += 1;
                length = at;
            } else if byte == b'.' {
                at += 1;
            } else {
                break;
            }
        }
        (at, length)
    }

    /// Whether `c` may start the production. ASCII digits are handled by
    /// [`Self::accepts_ascii`].
    pub(super) fn accepts_first(self, c: char) -> bool {
        match self {
            Self::PnPrefix => CharClass::is_base(c),
            Self::PnLocal | Self::PnLocalSparql10 => CharClass::is_base_or_underscore(c),
        }
    }

    /// Whether the ASCII byte (not `.`, `:`, `%` or `\`) is a name
    /// character here.
    pub(super) fn accepts_ascii(self, byte: u8, first: bool) -> bool {
        let class = AsciiClass::of(byte);
        match (self, first) {
            (Self::PnPrefix, true) => byte.is_ascii_alphabetic(),
            (_, true) => class.is_start() || class.is_digit(),
            (_, false) => class.is_name(),
        }
    }

    /// Whether `PLX` escapes and `:` are allowed.
    pub(super) const fn has_plx(self) -> bool {
        matches!(self, Self::PnLocal)
    }
}
