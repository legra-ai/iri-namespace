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

impl NameScan {
    /// A scan that stopped at `stop` on a byte that cannot continue the
    /// name.
    #[inline]
    const fn stopped(length: usize, stop: usize) -> Self {
        Self {
            length,
            stop,
            open: false,
        }
    }
}

impl NameProduction {
    /// Scan `window` from its first byte.
    #[must_use]
    #[inline]
    pub fn scan(self, window: &[u8]) -> NameScan {
        let mut at = 0;
        let mut length = 0;
        if let Some(&byte) = window.first()
            && self.is_plain_ascii(byte)
        {
            if !self.accepts_ascii(byte, true) {
                return NameScan::stopped(0, 0);
            }
            (at, length) = (1, 1);
        }
        loop {
            if at > 0 {
                (at, length) = Self::ascii_tail(window, at, length);
                if let Some(&byte) = window.get(at)
                    && self.is_plain_ascii(byte)
                {
                    // Neither a name character nor `.`: the name ends.
                    return NameScan::stopped(length, at);
                }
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

    /// [`Self::scan`] `window`, with the name's text: the first
    /// [`NameScan::length`] bytes, which the scan read as whole UTF-8
    /// scalars, so they are not checked again.
    #[must_use]
    #[inline]
    pub fn scan_text(self, window: &[u8]) -> (NameScan, &str) {
        let scan = self.scan(window);
        let name = &window[..scan.length];
        debug_assert!(core::str::from_utf8(name).is_ok());
        // SAFETY: `scan` accepts a byte only as an ASCII name byte, a `.`,
        // a `PLX` byte, or part of a scalar that `Unit::scalar` decoded with
        // `str::from_utf8`, and `length` ends after an accepted unit, so
        // `name` is whole UTF-8 scalars.
        let text = unsafe { core::str::from_utf8_unchecked(name) };
        (scan, text)
    }

    /// Whether all of `text`, which is ASCII, is this production, by the
    /// same ASCII classes as [`Self::scan`] without its per-unit dispatch.
    /// `None` for a production with `PLX` escapes, whose bytes need that
    /// dispatch.
    #[inline]
    pub(crate) fn accepts_ascii_text(self, text: &[u8]) -> Option<bool> {
        if self.has_plx() {
            return None;
        }
        let (&first, rest) = text.split_first()?;
        Some(
            self.accepts_ascii(first, true)
                && rest
                    .iter()
                    .all(|&byte| byte == b'.' || AsciiClass::of(byte).is_name())
                && rest.last() != Some(&b'.'),
        )
    }

    /// Whether `byte` is ASCII and decided by [`Self::accepts_ascii`]
    /// alone: not `.`, and not a `PLX` byte where escapes are allowed.
    #[inline]
    const fn is_plain_ascii(self, byte: u8) -> bool {
        byte.is_ascii() && byte != b'.' && !(self.has_plx() && matches!(byte, b':' | b'%' | b'\\'))
    }

    /// Consume a run of ASCII name characters and dots after the head,
    /// the common case, without the per-unit dispatch. Dots are not part
    /// of the name's `length` until a name character follows them.
    #[inline]
    fn ascii_tail(window: &[u8], mut at: usize, mut length: usize) -> (usize, usize) {
        while let Some(&byte) = window.get(at) {
            if AsciiClass::of(byte).is_name() {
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
    #[inline]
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
