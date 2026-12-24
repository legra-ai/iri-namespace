//! [`PrefixRules`] — the frozen rules of prefix generation.

use borrow_or_share::Bos;
use iri_rfc3987::Iri;

use super::candidate::Candidates;
use crate::prefix_label::PrefixLabel;

/// The rules that generate a prefix, in one place.
///
/// **These rules are frozen.** A canonical form writes generated prefixes,
/// so changing a word list, a limit or the order of the steps changes the
/// bytes of documents that already exist.
///
/// # Words
///
/// The path of the namespace is divided at `/`, `?` and `#` (a URN also at
/// `:`). In each segment, percent escapes and characters that an XML
/// `NCName` cannot hold are dropped, a name in mixed case is divided into
/// its words with `-`, and letters are made lower case:
/// `MetadataFBCDebtAndEquities` gives `metadata-fbc-debt-and-equities`. A word
/// starts at a capital after a small letter or a digit, and at the last
/// capital of a run that a small letter follows, except the `s` of a plural
/// (`OpenAPIs` gives `open-apis`). A version or date is not divided. A segment
/// *carries meaning* unless it
///
/// - is a version or a date: an optional `v`, then digits, optionally in
///   groups joined by `.`, `-` or `_` (`v2`, `1.0`, `2024`, `20240101`,
///   `2024-01-01`), or a year and quarter (`2024Q1`);
/// - is one of [`Self::GENERIC_SEGMENTS`];
/// - has no letter left.
///
/// # Main label of the host
///
/// The host label just before the top-level domain: `acme` for
/// `data.acme.org`. If the top-level domain has two letters (a country) and
/// the label before it is one of [`Self::COUNTRY_REGISTRY_LABELS`], that
/// label belongs to the country's registry and is passed over too: `acme`
/// for `www.acme.co.uk`. A host of one label is its own main label, and an
/// IP address has none. In a URN, the namespace identifier (`example` in
/// `urn:example:…`) takes the place of the host.
///
/// The public-suffix list is deliberately not used. It would say `acme`
/// instead of `github` for `acme.github.io`, but it changes every few
/// weeks, and with it generated prefixes would change. A clash between two
/// such hosts is settled by the steps below.
///
/// # Steps
///
/// A namespace takes the first of these labels that no other namespace has:
///
/// 1. its last segment that carries meaning: `analytics`;
/// 2. the same with one more such segment from its left, again and again,
///    up to [`Self::MAX_SEGMENTS`]: `utilities-analytics`;
/// 3. the main label of the host in front of that: `acme-shipping`;
/// 4. the main label of the host in front of *every* segment, also those
///    without meaning: `acme-vocab-v2-shipping`;
/// 5. the whole host name and port in front of every segment:
///    `data-acme-org-vocab-v2-shipping`;
/// 6. the label of step 3 (or `ns` if no step gives one), `-`, and 8 (then
///    16) hexadecimal digits of the FNV-1a 64-bit hash of the namespace:
///    `acme-shipping-1f3a9c0e`;
/// 7. if even those are equal, that label and a number, counting from 2 in
///    the code-point order of the namespaces.
///
/// When several namespaces want one label, **all** of them go to their next
/// step at the same moment, so the result does not depend on the order in
/// which they are presented. A label that was declared, compared without
/// regard to letter case, is never given out.
///
/// # Almost equal namespaces
///
/// A namespace that differs from another one only as
/// [`NamespaceDifference`](crate::NamespaceDifference) lists is not named by
/// these steps. It gets the prefix of the other one and words for each
/// difference: `http` or `https`; `hash`, `slash`, `slash-hash` or `bare`
/// for its ending; `www` or `no-www`; `host-case`. An `https:` copy of
/// `skos` becomes `skos-https`. If that is taken, steps 6 and 7 follow.
///
/// # Legal labels
///
/// Characters that cannot start a Turtle prefix are removed from the start
/// of a label, and `.` from its end. A label that starts with `xml` is
/// passed over because XML reserves it: `http://www.w3.org/2001/XMLSchema#`
/// becomes `w3-xml-schema`. Every generated label can therefore be used in
/// every syntax of [`NameSyntax`](crate::NameSyntax) that has prefixes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PrefixRules;

impl PrefixRules {
    /// Segments that say nothing about the namespace, in lower case.
    pub const GENERIC_SEGMENTS: [&'static str; 7] =
        ["ontology", "ns", "vocab", "schema", "core", "terms", "def"];

    /// Labels under which country registries hand out names, as in
    /// `acme.co.uk`.
    pub const COUNTRY_REGISTRY_LABELS: [&'static str; 11] = [
        "ac", "co", "com", "edu", "go", "gob", "gov", "mil", "net", "or", "org",
    ];

    /// The most segments that are joined, one at a time, before the host
    /// label is taken in.
    pub const MAX_SEGMENTS: usize = 8;

    /// Labels that start with this are reserved by XML.
    pub(super) const RESERVED_START: &'static str = "xml";

    /// What a namespace without any usable word is called, in front of its
    /// digest.
    pub(super) const NAMELESS: &'static str = "ns";

    /// The label `namespace` gets when no other namespace wants it.
    ///
    /// For a whole document use [`PrefixResolver`](crate::PrefixResolver),
    /// which also settles clashes.
    ///
    /// # Panics
    ///
    /// Never: every generated label is an `NCName`.
    #[must_use]
    pub fn label<T: Bos<str>>(namespace: &Iri<T>) -> PrefixLabel<String> {
        let candidates = Candidates::of(namespace.as_str());
        PrefixLabel::try_new(candidates.first_label()).expect("generated labels are NCNames")
    }
}
