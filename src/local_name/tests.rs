//! The ASCII byte-table paths agree with the Unicode reference checks.

use proptest::prelude::*;

use super::LocalNameError;
use super::ncname::NcNameLocal;
use super::pn_local::PnLocal;
use super::sparql10::PnLocal10;

/// One grammar's dispatching validator next to its reference check.
struct Pair {
    fast: fn(&str) -> Result<(), LocalNameError>,
    reference: fn(&str) -> Result<(), LocalNameError>,
}

impl Pair {
    const ALL: [Self; 3] = [
        Self {
            fast: PnLocal10::validate,
            reference: PnLocal10::validate_unicode,
        },
        Self {
            fast: PnLocal::validate,
            reference: PnLocal::validate_unicode,
        },
        Self {
            fast: NcNameLocal::validate,
            reference: NcNameLocal::validate_unicode,
        },
    ];

    fn assert_agree(&self, text: &str) {
        assert_eq!((self.fast)(text), (self.reference)(text), "{text:?}");
    }

    fn assert_all_agree(text: &str) {
        for pair in &Self::ALL {
            pair.assert_agree(text);
        }
    }
}

#[test]
fn every_ascii_string_up_to_three_bytes_agrees() {
    let bytes = 0_u8..128;
    Pair::assert_all_agree("");
    for a in bytes.clone() {
        Pair::assert_all_agree(&String::from(char::from(a)));
        for b in bytes.clone() {
            let two: String = [a, b].into_iter().map(char::from).collect();
            Pair::assert_all_agree(&two);
            for c in *b".%\\a0-:F~ " {
                Pair::assert_all_agree(&format!("{two}{}", char::from(c)));
            }
        }
    }
}

#[test]
fn spec_examples_keep_their_verdicts() {
    for ok in ["Person", "_a", "1st", "a.b", "a-b", "A_9.z"] {
        assert_eq!(PnLocal10::validate(ok), Ok(()), "{ok:?}");
    }
    for bad in ["", "a.", "-a", "a:b", "a%20", "a\\.b", "a/b", "a#b", ".a"] {
        assert!(PnLocal10::validate(bad).is_err(), "{bad:?}");
    }
    for ok in ["", "a:b", "1", "a%20b", "a\\.b", "a\\~", ":", "a.b", "-"] {
        let verdict = PnLocal::validate(ok);
        assert_eq!(verdict.is_ok(), ok != "-", "{ok:?}");
    }
    for bad in ["a.", ".a", "%2", "\\a", "a b"] {
        assert!(PnLocal::validate(bad).is_err(), "{bad:?}");
    }
    for ok in ["a", "_x.y-1", "A"] {
        assert_eq!(NcNameLocal::validate(ok), Ok(()), "{ok:?}");
    }
    for bad in ["", "1a", "a:b", "-a", "a b"] {
        assert!(NcNameLocal::validate(bad).is_err(), "{bad:?}");
    }
}

proptest! {
    #[test]
    fn ascii_names_agree(text in "[ -~]{0,24}") {
        Pair::assert_all_agree(&text);
    }

    #[test]
    fn name_shaped_ascii_agrees(text in "[A-Za-z0-9_.:%\\\\~-]{0,24}") {
        Pair::assert_all_agree(&text);
    }

    #[test]
    fn mixed_unicode_names_agree(text in "[a-z0-9_.\u{B7}\u{C0}-\u{2FF}\u{300}-\u{36F}\u{203F}\u{10000}-]{0,16}") {
        Pair::assert_all_agree(&text);
    }

    #[test]
    fn long_name_runs_with_one_stop_agree(
        head in "[A-Za-z0-9_-]{0,40}",
        stop in "[ -~]",
        tail in "[A-Za-z0-9_.-]{0,20}",
    ) {
        Pair::assert_all_agree(&format!("{head}{stop}{tail}"));
        Pair::assert_all_agree(&format!("a{head}.{tail}{stop}"));
    }
}
