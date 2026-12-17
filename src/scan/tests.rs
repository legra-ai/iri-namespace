//! Scans agree with the grammar validators and report open windows.

use proptest::prelude::*;

use super::NameProduction;
use crate::LocalGrammar;

fn scan(production: NameProduction, text: &str) -> (usize, bool) {
    let scan = production.scan(text.as_bytes());
    (scan.length(), scan.is_open())
}

#[test]
fn trailing_dots_stay_outside_and_keep_the_window_open() {
    assert_eq!(scan(NameProduction::PnLocalSparql10, "a.b.."), (3, true));
    assert_eq!(scan(NameProduction::PnLocalSparql10, "a.b. "), (3, false));
    assert_eq!(scan(NameProduction::PnPrefix, "ex.a:"), (4, false));
}

#[test]
fn heads_follow_each_production() {
    assert_eq!(scan(NameProduction::PnPrefix, "1a"), (0, false));
    assert_eq!(scan(NameProduction::PnPrefix, "_a"), (0, false));
    assert_eq!(scan(NameProduction::PnLocalSparql10, "1a "), (2, false));
    assert_eq!(scan(NameProduction::PnLocalSparql10, ":a"), (0, false));
    assert_eq!(scan(NameProduction::PnLocal, ":a "), (2, false));
    assert_eq!(scan(NameProduction::PnLocal, ".a"), (0, false));
}

#[test]
fn escapes_and_scalars_cut_by_the_window_are_open() {
    assert_eq!(scan(NameProduction::PnLocal, "a%4"), (1, true));
    assert_eq!(scan(NameProduction::PnLocal, "a\\"), (1, true));
    assert_eq!(scan(NameProduction::PnLocal, "a%4g"), (1, false));
    let e_acute = "aé".as_bytes();
    let cut = NameProduction::PnLocalSparql10.scan(&e_acute[..2]);
    assert_eq!((cut.length(), cut.is_open()), (1, true));
    let invalid = NameProduction::PnLocalSparql10.scan(b"a\xC3(");
    assert_eq!((invalid.length(), invalid.is_open()), (1, false));
}

#[test]
fn the_sparql10_scan_is_the_blank_label_body() {
    assert_eq!(
        scan(NameProduction::PnLocalSparql10, "b0-x\u{B7}y "),
        (7, false)
    );
    assert_eq!(scan(NameProduction::PnLocalSparql10, "-x"), (0, false));
}

fn whole(production: NameProduction, text: &str) -> bool {
    let scan = production.scan(text.as_bytes());
    scan.length() == text.len() && !text.is_empty()
}

proptest! {
    #[test]
    fn a_whole_scan_is_a_valid_local_name(text in "[A-Za-z0-9_.:%\\\\~\u{B7}\u{C0}-\u{2FF}-]{1,16}") {
        prop_assert_eq!(
            whole(NameProduction::PnLocal, &text),
            LocalGrammar::PnLocal.validate(&text).is_ok()
        );
        prop_assert_eq!(
            whole(NameProduction::PnLocalSparql10, &text),
            LocalGrammar::PnLocalSparql10.validate(&text).is_ok()
        );
    }

    #[test]
    fn scans_never_end_past_their_stop(text in "[ -~\u{C0}-\u{2FF}]{0,16}") {
        for production in [NameProduction::PnPrefix, NameProduction::PnLocal, NameProduction::PnLocalSparql10] {
            let scan = production.scan(text.as_bytes());
            prop_assert!(scan.length() <= scan.stop());
            prop_assert!(scan.stop() <= text.len());
        }
    }
}

proptest::proptest! {
    #[test]
    fn scanned_text_is_the_scanned_bytes(bytes in proptest::collection::vec(proptest::num::u8::ANY, 0..24)) {
        for production in [NameProduction::PnPrefix, NameProduction::PnLocal, NameProduction::PnLocalSparql10] {
            let (scan, text) = production.scan_text(&bytes);
            proptest::prop_assert_eq!(text.as_bytes(), &bytes[..scan.length()]);
            proptest::prop_assert!(core::str::from_utf8(text.as_bytes()).is_ok());
        }
    }
}

proptest::proptest! {
    #[test]
    fn scanned_text_of_unicode_text(text in "\\PC{0,12}", cut in 0_usize..48) {
        let bytes = text.as_bytes();
        let window = &bytes[..cut.min(bytes.len())];
        for production in [NameProduction::PnPrefix, NameProduction::PnLocal, NameProduction::PnLocalSparql10] {
            let (scan, name) = production.scan_text(window);
            proptest::prop_assert_eq!(name.as_bytes(), &window[..scan.length()]);
        }
    }
}
