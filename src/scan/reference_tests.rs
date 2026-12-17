//! The fast scan against the reference slow path: one [`Unit`] at a time,
//! with no ASCII run or word classification. Length, stop position and
//! openness must agree on every window.

use proptest::prelude::*;

use super::NameProduction;
use super::unit::Unit;

const PRODUCTIONS: [NameProduction; 3] = [
    NameProduction::PnPrefix,
    NameProduction::PnLocal,
    NameProduction::PnLocalSparql10,
];

/// `(length, stop, open)` by the unit-at-a-time reference.
fn reference(production: NameProduction, window: &[u8]) -> (usize, usize, bool) {
    let (mut at, mut length) = (0, 0);
    loop {
        match Unit::read(production, window, at) {
            Unit::Name(width) => {
                at += width;
                length = at;
            }
            Unit::Dot => at += 1,
            Unit::End | Unit::Truncated => return (length, at, true),
            Unit::Stop => return (length, at, false),
        }
    }
}

fn fast(production: NameProduction, window: &[u8]) -> (usize, usize, bool) {
    let scan = production.scan(window);
    (scan.length(), scan.stop(), scan.is_open())
}

/// Name-heavy bytes: long ASCII runs broken by dots, escapes, stops,
/// multi-byte scalars and stray bytes.
fn name_heavy() -> impl Strategy<Value = Vec<u8>> {
    let piece = prop_oneof![
        12 => proptest::sample::select(b"aZz_-09Q".to_vec()).prop_map(|byte| vec![byte]),
        3 => Just(b".".to_vec()),
        1 => proptest::sample::select(b":%\\ ;,~#@/\t\n".to_vec()).prop_map(|byte| vec![byte]),
        1 => Just("\u{E9}".as_bytes().to_vec()),
        1 => Just("\u{B7}".as_bytes().to_vec()),
        1 => Just("\u{1F600}".as_bytes().to_vec()),
        1 => any::<u8>().prop_map(|byte| vec![byte]),
    ];
    proptest::collection::vec(piece, 0..48).prop_map(|pieces| pieces.concat())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2048))]

    #[test]
    fn the_scan_matches_the_reference_on_name_heavy_windows(bytes in name_heavy(), cut in 0_usize..96) {
        let window = &bytes[..cut.min(bytes.len())];
        for production in PRODUCTIONS {
            prop_assert_eq!(fast(production, window), reference(production, window), "{:?} {:?}", production, window);
        }
    }

    #[test]
    fn the_scan_matches_the_reference_on_arbitrary_bytes(bytes in proptest::collection::vec(any::<u8>(), 0..40)) {
        for production in PRODUCTIONS {
            prop_assert_eq!(fast(production, &bytes), reference(production, &bytes));
        }
    }
}
