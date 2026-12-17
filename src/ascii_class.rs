//! [`AsciiClass`] — a byte table for the ASCII subset of the W3C name
//! character classes, the fast path in front of the full Unicode checks in
//! [`crate::chars::CharClass`].

/// The name-grammar classes of one ASCII byte, as bit flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AsciiClass(u8);

impl AsciiClass {
    /// `PN_CHARS_U` / XML `NCName` start: `A-Z`, `a-z`, `_`.
    const START: u8 = 1;
    /// `PN_CHARS` / XML `NameChar` minus `:` and `.`: start, `-`, `0-9`.
    const NAME: u8 = 1 << 1;
    /// `0-9`.
    const DIGIT: u8 = 1 << 2;

    /// The classes of every byte; non-ASCII bytes have none.
    const TABLE: [Self; 256] = Self::table();

    const fn table() -> [Self; 256] {
        let mut table = [Self(0); 256];
        let mut byte: u8 = 0;
        while byte < 128 {
            table[byte as usize] = Self::classify(byte);
            byte += 1;
        }
        table
    }

    const fn classify(byte: u8) -> Self {
        Self(match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'_' => Self::START | Self::NAME,
            b'0'..=b'9' => Self::DIGIT | Self::NAME,
            b'-' => Self::NAME,
            _ => 0,
        })
    }

    /// The classes of `byte`; none for a non-ASCII byte.
    #[inline]
    pub(crate) const fn of(byte: u8) -> Self {
        Self::TABLE[byte as usize]
    }

    /// The classes of `c` when it is ASCII.
    #[inline]
    pub(crate) fn of_char(c: char) -> Option<Self> {
        u8::try_from(c).ok().filter(u8::is_ascii).map(Self::of)
    }

    /// `PN_CHARS_U`: `PN_CHARS_BASE | '_'`.
    #[inline]
    pub(crate) const fn is_start(self) -> bool {
        self.0 & Self::START != 0
    }

    /// `PN_CHARS`.
    #[inline]
    pub(crate) const fn is_name(self) -> bool {
        self.0 & Self::NAME != 0
    }

    /// `[0-9]`.
    #[inline]
    pub(crate) const fn is_digit(self) -> bool {
        self.0 & Self::DIGIT != 0
    }
}

#[cfg(test)]
mod tests {
    use super::AsciiClass;
    use crate::chars::CharClass;

    #[test]
    fn the_table_matches_the_unicode_ranges_for_every_ascii_byte() {
        for byte in 0_u8..128 {
            let c = char::from(byte);
            let class = AsciiClass::of(byte);
            let start = c == '_' || CharClass::is_base(c);
            assert_eq!(class.is_start(), start, "{c:?}");
            assert_eq!(class.is_digit(), c.is_ascii_digit(), "{c:?}");
            assert_eq!(
                class.is_name(),
                start || c == '-' || c.is_ascii_digit(),
                "{c:?}"
            );
        }
    }
}
