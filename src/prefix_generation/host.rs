//! [`Host`] — the host name of a namespace, as words for a label.

use super::rules::PrefixRules;
use super::words::Word;

/// A host name with an optional port, or what takes its place in a URN.
#[derive(Debug, Clone, Copy)]
pub(super) struct Host<'a> {
    name: &'a str,
    port: Option<&'a str>,
}

impl<'a> Host<'a> {
    pub(super) const fn new(name: &'a str, port: Option<&'a str>) -> Self {
        Self { name, port }
    }

    fn labels(self) -> impl DoubleEndedIterator<Item = &'a str> + Clone {
        self.name.split('.').filter(|label| !label.is_empty())
    }

    fn is_ip_address(self) -> bool {
        self.name.starts_with('[')
            || self
                .labels()
                .all(|label| label.bytes().all(|byte| byte.is_ascii_digit()))
    }

    /// The main label; see [`PrefixRules`].
    pub(super) fn main_label(self) -> Option<String> {
        if self.is_ip_address() {
            return None;
        }
        let mut labels = self.labels().rev().peekable();
        let top = labels.next()?;
        let mut main = labels.next().unwrap_or(top);
        if labels.peek().is_some() && Self::is_country_registry(top, main) {
            main = labels.next().unwrap_or(main);
        }
        Word::of_host(main).into_text()
    }

    fn is_country_registry(top: &str, label: &str) -> bool {
        top.len() == 2
            && PrefixRules::COUNTRY_REGISTRY_LABELS
                .iter()
                .any(|known| label.eq_ignore_ascii_case(known))
    }

    /// Every label and the port, joined by `-`.
    pub(super) fn whole(self) -> Option<String> {
        let words: Vec<String> = self
            .labels()
            .chain(self.port)
            .filter_map(|label| Word::of_host(label).into_text())
            .collect();
        (!words.is_empty()).then(|| words.join("-"))
    }
}
