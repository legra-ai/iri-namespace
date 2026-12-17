//! [`NameBlock::of`] in portable branch-free code, one bit per byte.

use super::NameBlock;

impl NameBlock {
    /// Mask bits per byte.
    pub(super) const LANE_BITS: u32 = 1;

    /// Classify `bytes`.
    #[inline]
    pub(crate) fn of(bytes: &[u8; Self::WIDTH]) -> Self {
        let (names, dots) =
            bytes
                .iter()
                .enumerate()
                .fold((0, 0), |(names, dots), (lane, &byte)| {
                    (
                        names | (u64::from(Self::is_name(byte)) << lane),
                        dots | (u64::from(byte == b'.') << lane),
                    )
                });
        Self::new(names, dots)
    }

    /// `[A-Za-z0-9_-]`; every non-ASCII byte fails each test.
    #[inline]
    const fn is_name(byte: u8) -> bool {
        (byte | 0x20).wrapping_sub(b'a') < 26
            || byte.wrapping_sub(b'0') < 10
            || byte == b'_'
            || byte == b'-'
    }
}
