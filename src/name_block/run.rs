//! [`DottedRun`]: a run of ASCII name characters and dots, block by block.

use super::NameBlock;
use crate::ascii_class::AsciiClass;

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
    /// a block at a time, then byte by byte for the last few. A run that
    /// stops at its first byte costs one table load, not a block.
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
        let mut blocks = bytes.chunks_exact(NameBlock::WIDTH);
        for chunk in &mut blocks {
            let mut bytes = [0; NameBlock::WIDTH];
            bytes.copy_from_slice(chunk);
            let block = NameBlock::of(&bytes).dotted();
            if block.name_end > 0 {
                run.name_end = run.end + block.name_end;
            }
            run.end += block.end;
            if block.end < NameBlock::WIDTH {
                return run;
            }
        }
        for &byte in blocks.remainder() {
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
