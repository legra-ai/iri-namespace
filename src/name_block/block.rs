//! [`NameBlock`] and its leading run [`BlockRun`].

/// Name characters and dots among [`Self::WIDTH`] consecutive bytes, as
/// masks of [`Self::LANE_BITS`] bits per byte, first byte lowest. The lane
/// width is whatever the target's compare-to-mask step yields cheapest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NameBlock {
    names: u64,
    dots: u64,
}

impl NameBlock {
    /// Bytes per block, as a lane count.
    const LANES: u32 = 16;
    /// Bytes per block.
    pub(crate) const WIDTH: usize = Self::LANES as usize;
    /// Every lane bit of a block.
    const ALL: u64 = u64::MAX >> (u64::BITS - Self::LANE_BITS * Self::LANES);

    /// A block from its name and dot masks.
    #[inline]
    pub(super) const fn new(names: u64, dots: u64) -> Self {
        Self { names, dots }
    }

    /// The leading run of name characters and dots in this block.
    #[inline]
    pub(crate) const fn dotted(self) -> BlockRun {
        let stops = !(self.names | self.dots) & Self::ALL;
        let end = if stops == 0 {
            Self::LANES
        } else {
            stops.trailing_zeros() / Self::LANE_BITS
        };
        // The name lanes before the first stop.
        let before = self.names & Self::below(end * Self::LANE_BITS);
        BlockRun {
            end: end as usize,
            name_end: (u64::BITS - before.leading_zeros()).div_ceil(Self::LANE_BITS) as usize,
        }
    }

    /// Every bit below bit `bit`, `0..=64`.
    #[inline]
    const fn below(bit: u32) -> u64 {
        match u64::MAX.checked_shl(bit) {
            Some(above) => !above,
            None => u64::MAX,
        }
    }
}

/// The leading run of ASCII name characters and dots in one [`NameBlock`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BlockRun {
    /// Bytes of the run, `0..=16`.
    pub(super) end: usize,
    /// End of the run's last name character, `0..=end`.
    pub(super) name_end: usize,
}
