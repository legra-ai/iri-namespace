//! [`NameBlock::of`] with SSE2 (baseline on `x86_64`), one bit per byte.

use core::arch::x86_64::{
    __m128i, _mm_and_si128, _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_cmplt_epi8, _mm_loadu_si128,
    _mm_movemask_epi8, _mm_or_si128, _mm_set1_epi8,
};

use super::NameBlock;

impl NameBlock {
    /// Mask bits per byte.
    pub(super) const LANE_BITS: u32 = 1;

    /// Classify `bytes`. Signed compares reject every non-ASCII byte,
    /// which is negative as an `i8`, in each range test.
    #[inline]
    pub(crate) fn of(bytes: &[u8; Self::WIDTH]) -> Self {
        const { assert!(cfg!(target_feature = "sse2")) };
        // SAFETY: `sse2` is enabled for the whole build (asserted above), so
        // the target-feature function runs on every CPU this code runs on.
        unsafe { Self::classify(bytes) }
    }

    #[inline]
    #[target_feature(enable = "sse2")]
    fn classify(bytes: &[u8; Self::WIDTH]) -> Self {
        // SAFETY: `bytes` is 16 readable bytes and the load is unaligned.
        #[expect(
            clippy::cast_ptr_alignment,
            reason = "`_mm_loadu_si128` loads unaligned"
        )]
        let v = unsafe { _mm_loadu_si128(bytes.as_ptr().cast::<__m128i>()) };
        let lower = _mm_or_si128(v, Self::splat(0x20));
        let letter = Self::within(lower, b'a', b'z');
        let digit = Self::within(v, b'0', b'9');
        let marks = _mm_or_si128(
            _mm_cmpeq_epi8(v, Self::splat(b'_')),
            _mm_cmpeq_epi8(v, Self::splat(b'-')),
        );
        let names = _mm_or_si128(_mm_or_si128(letter, digit), marks);
        let dots = _mm_cmpeq_epi8(v, Self::splat(b'.'));
        Self::new(Self::movemask(names), Self::movemask(dots))
    }

    /// Lanes of `v` in `first..=last`, both ASCII.
    #[inline]
    #[target_feature(enable = "sse2")]
    fn within(v: __m128i, first: u8, last: u8) -> __m128i {
        _mm_and_si128(
            _mm_cmpgt_epi8(v, Self::splat(first - 1)),
            _mm_cmplt_epi8(v, Self::splat(last + 1)),
        )
    }

    #[inline]
    #[target_feature(enable = "sse2")]
    fn splat(byte: u8) -> __m128i {
        _mm_set1_epi8(byte.cast_signed())
    }

    #[inline]
    #[target_feature(enable = "sse2")]
    fn movemask(lanes: __m128i) -> u64 {
        u64::from(_mm_movemask_epi8(lanes).cast_unsigned())
    }
}
