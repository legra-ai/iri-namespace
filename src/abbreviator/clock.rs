//! A small memory with second-chance (CLOCK) replacement, so that a stream of
//! texts that occur once does not push out those that keep coming.

/// Up to `N` entries, each with a mark that is set when it is found.
#[derive(Debug, Clone)]
pub(super) struct Clock<T, const N: usize> {
    slots: [Option<T>; N],
    marked: [bool; N],
    hand: usize,
}

impl<T, const N: usize> Clock<T, N> {
    pub(super) const fn new() -> Self {
        Self {
            slots: [const { None }; N],
            marked: [false; N],
            hand: 0,
        }
    }

    /// A slot with an entry that `matches` accepts, which gets its mark. The
    /// slot `hint` is tried first, and becomes the one that is found.
    #[inline]
    pub(super) fn find(&mut self, hint: &mut usize, matches: impl Fn(&T) -> bool) -> Option<usize> {
        let accepts = |slot: usize| self.slots[slot].as_ref().is_some_and(&matches);
        let slot = if accepts(*hint) {
            *hint
        } else {
            (0..N).find(|&slot| accepts(slot))?
        };
        self.marked[slot] = true;
        *hint = slot;
        Some(slot)
    }

    /// The entry in `slot`, which [`Self::find`] found.
    #[inline]
    pub(super) fn get(&self, slot: usize) -> &T {
        self.slots[slot].as_ref().expect("found slots are filled")
    }

    /// Empty the slots with an entry that `matches` accepts.
    pub(super) fn forget(&mut self, matches: impl Fn(&T) -> bool) {
        for slot in &mut self.slots {
            if slot.as_ref().is_some_and(&matches) {
                *slot = None;
            }
        }
    }

    /// The slot to overwrite: the first one from the hand that was not found
    /// since the hand last passed it.
    pub(super) fn victim(&mut self) -> &mut Option<T> {
        while self.marked[self.hand] {
            self.marked[self.hand] = false;
            self.hand = (self.hand + 1) % N;
        }
        let slot = self.hand;
        self.hand = (self.hand + 1) % N;
        &mut self.slots[slot]
    }
}
