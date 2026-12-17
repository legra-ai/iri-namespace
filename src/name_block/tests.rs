//! Blocks and runs against the byte table.

use proptest::prelude::*;

use super::{DottedRun, NameBlock};
use crate::ascii_class::AsciiClass;

#[test]
fn every_byte_in_every_lane_matches_the_table() {
    for lane in 0..NameBlock::WIDTH {
        for byte in 0_u8..=255 {
            for fill in *b"a." {
                let mut bytes = [fill; NameBlock::WIDTH];
                bytes[lane] = byte;
                let mut expected = dotted_reference(&bytes);
                expected.end = expected.end.min(NameBlock::WIDTH);
                let block = NameBlock::of(&bytes).dotted();
                assert_eq!(
                    (block.end, block.name_end),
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
