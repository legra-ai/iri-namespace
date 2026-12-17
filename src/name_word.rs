//! [`NameWord`] — eight bytes classified at once (SWAR), the fast path for
//! runs of ASCII name characters in front of [`crate::ascii_class::AsciiClass`].
//!
//! An ASCII name character is `[A-Za-z0-9_-]`: the ASCII subset of
//! `PN_CHARS` and of XML `NameChar` without `:` and `.`. A word answers how
//! many of its leading bytes are such characters with a few integer
//! operations and no per-byte branch, on every target.

use crate::ascii_class::AsciiClass;

/// Eight consecutive bytes of a window, least significant byte first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NameWord(u64);

impl NameWord {
    /// Bytes per word.
    pub(crate) const WIDTH: usize = 8;
    /// `0x01` in every byte.
    const ONES: u64 = u64::from_ne_bytes([0x01; 8]);
    /// The high bit of every byte.
    const HIGH: u64 = Self::ONES * 0x80;
    /// The low seven bits of every byte.
    const LOW: u64 = Self::ONES * 0x7F;

    /// The word of the first [`Self::WIDTH`] bytes of `bytes`.
    #[inline]
    pub(crate) fn load(bytes: [u8; Self::WIDTH]) -> Self {
        Self(u64::from_le_bytes(bytes))
    }

    /// The leading run of ASCII name characters and dots in this word.
    #[inline]
    pub(crate) const fn dotted(self) -> WordRun {
        let names = self.name_mask();
        let dots = Self::equal(self.0 & Self::LOW, b'.') & !self.0;
        let stops = !(names | dots) & Self::HIGH;
        let end = stops.trailing_zeros() / 8;
        // The name bytes before the first stop; `end` is 8 with no stop.
        let before = names & Self::below(end);
        let name_end = (u64::BITS - before.leading_zeros()).div_ceil(8);
        WordRun {
            end: end as usize,
            name_end: name_end as usize,
        }
    }

    /// Every bit of the bytes before byte `lane`, `0..=8`.
    #[inline]
    const fn below(lane: u32) -> u64 {
        match u64::MAX.checked_shl(lane * 8) {
            Some(above) => !above,
            None => u64::MAX,
        }
    }

    /// The high bit of every byte that is an ASCII name character.
    #[inline]
    const fn name_mask(self) -> u64 {
        let ascii = !self.0 & Self::HIGH;
        let low = self.0 & Self::LOW;
        let letter = Self::within(low | (Self::ONES * 0x20), b'a', b'z');
        let digit = Self::within(low, b'0', b'9');
        let mark = Self::equal(low, b'_') | Self::equal(low, b'-');
        (letter | digit | mark) & ascii
    }

    /// The high bit of every byte of `low` (each `< 0x80`) in
    /// `first..=last`. No sum carries into the next byte.
    #[inline]
    const fn within(low: u64, first: u8, last: u8) -> u64 {
        let at_least = low + Self::ONES * (0x80 - first as u64);
        let above = low + Self::ONES * (0x7F - last as u64);
        at_least & !above & Self::HIGH
    }

    /// The high bit of every byte of `low` (each `< 0x80`) equal to
    /// `byte`.
    #[inline]
    const fn equal(low: u64, byte: u8) -> u64 {
        let diff = low ^ (Self::ONES * byte as u64);
        !((diff + Self::LOW) | diff) & Self::HIGH
    }
}

/// The leading run of ASCII name characters and dots in one [`NameWord`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WordRun {
    /// Bytes of the run, `0..=8`.
    end: usize,
    /// End of the run's last name character, `0..=end`.
    name_end: usize,
}

/// How far a run of ASCII name characters and `.` reaches into a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DottedRun {
    /// Bytes consumed: name characters and dots.
    pub(crate) end: usize,
    /// End of the last name character; trailing dots lie between this and
    /// [`Self::end`].
    pub(crate) name_end: usize,
}

impl DottedRun {
    /// The run of ASCII name characters and dots at the start of `bytes`:
    /// a word at a time, then byte by byte for the last few. A run that
    /// stops at its first byte costs one table load, not a word.
    #[inline]
    pub(crate) fn of(bytes: &[u8]) -> Self {
        let mut run = Self {
            end: 0,
            name_end: 0,
        };
        match bytes.first() {
            Some(&byte) if byte == b'.' || AsciiClass::of(byte).is_name() => {}
            _ => return run,
        }
        let mut words = bytes.chunks_exact(NameWord::WIDTH);
        for chunk in &mut words {
            let mut bytes = [0; NameWord::WIDTH];
            bytes.copy_from_slice(chunk);
            let word = NameWord::load(bytes).dotted();
            if word.name_end > 0 {
                run.name_end = run.end + word.name_end;
            }
            run.end += word.end;
            if word.end < NameWord::WIDTH {
                return run;
            }
        }
        for &byte in words.remainder() {
            if AsciiClass::of(byte).is_name() {
                run.end += 1;
                run.name_end = run.end;
            } else if byte == b'.' {
                run.end += 1;
            } else {
                break;
            }
        }
        run
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{DottedRun, NameWord};
    use crate::ascii_class::AsciiClass;

    #[test]
    fn every_byte_in_every_lane_matches_the_table() {
        for lane in 0..NameWord::WIDTH {
            for byte in 0_u8..=255 {
                for fill in *b"a." {
                    let mut bytes = [fill; NameWord::WIDTH];
                    bytes[lane] = byte;
                    let mut expected = dotted_reference(&bytes);
                    expected.end = expected.end.min(NameWord::WIDTH);
                    let word = NameWord::load(bytes).dotted();
                    assert_eq!(
                        (word.end, word.name_end),
                        (expected.end, expected.name_end),
                        "{byte:#x}@{lane} in {fill}"
                    );
                }
            }
        }
    }

    fn dotted_reference(bytes: &[u8]) -> DottedRun {
        let mut run = DottedRun {
            end: 0,
            name_end: 0,
        };
        for &byte in bytes {
            if AsciiClass::of(byte).is_name() {
                run.end += 1;
                run.name_end = run.end;
            } else if byte == b'.' {
                run.end += 1;
            } else {
                break;
            }
        }
        run
    }

    proptest! {
        #[test]
        fn a_dotted_run_matches_the_byte_loop(
            bytes in proptest::collection::vec(
                prop_oneof![8 => proptest::sample::select(b"a.Z_-9.".to_vec()), 1 => any::<u8>()],
                0..40,
            )
        ) {
            prop_assert_eq!(DottedRun::of(&bytes), dotted_reference(&bytes));
        }
    }
}
