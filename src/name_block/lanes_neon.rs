//! [`NameBlock::of`] with NEON (baseline on `aarch64`), four bits per byte:
//! a narrowing shift packs the sixteen compare lanes into one `u64`.

use core::arch::aarch64::{
    uint8x16_t, vandq_u8, vceqq_u8, vcgeq_u8, vcleq_u8, vdupq_n_u8, vget_lane_u64, vld1q_u8,
    vorrq_u8, vreinterpret_u64_u8, vreinterpretq_u16_u8, vshrn_n_u16,
};

use super::NameBlock;

impl NameBlock {
    /// Mask bits per byte.
    pub(super) const LANE_BITS: u32 = 4;

    /// Classify `bytes`. Unsigned range tests reject every non-ASCII byte.
    #[inline]
    pub(crate) fn of(bytes: &[u8; Self::WIDTH]) -> Self {
        const { assert!(cfg!(target_feature = "neon")) };
        // SAFETY: `neon` is enabled for the whole build (asserted above), so
        // the target-feature function runs on every CPU this code runs on.
        unsafe { Self::classify(bytes) }
    }

    #[inline]
    #[target_feature(enable = "neon")]
    fn classify(bytes: &[u8; Self::WIDTH]) -> Self {
        // SAFETY: `bytes` is 16 readable bytes; `vld1q_u8` has no alignment
        // requirement.
        let v = unsafe { vld1q_u8(bytes.as_ptr()) };
        let lower = vorrq_u8(v, vdupq_n_u8(0x20));
        let letter = Self::within(lower, b'a', b'z');
        let digit = Self::within(v, b'0', b'9');
        let marks = vorrq_u8(vceqq_u8(v, vdupq_n_u8(b'_')), vceqq_u8(v, vdupq_n_u8(b'-')));
        let names = vorrq_u8(vorrq_u8(letter, digit), marks);
        let dots = vceqq_u8(v, vdupq_n_u8(b'.'));
        Self::new(Self::nibbles(names), Self::nibbles(dots))
    }

    /// Lanes of `v` in `first..=last`.
    #[inline]
    #[target_feature(enable = "neon")]
    fn within(v: uint8x16_t, first: u8, last: u8) -> uint8x16_t {
        vandq_u8(
            vcgeq_u8(v, vdupq_n_u8(first)),
            vcleq_u8(v, vdupq_n_u8(last)),
        )
    }

    /// Four bits per lane: the middle of each 16-bit pair, narrowed.
    #[inline]
    #[target_feature(enable = "neon")]
    fn nibbles(lanes: uint8x16_t) -> u64 {
        vget_lane_u64::<0>(vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(
            lanes,
        ))))
    }
}
