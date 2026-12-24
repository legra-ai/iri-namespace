//! [`Candidates`] — the labels a namespace may get, one step at a time.

use super::host::Host;
use super::rules::PrefixRules;
use super::shape::NamespaceShape;
use super::words::Word;
use crate::chars::CharClass;

/// One step of [`PrefixRules`] for one namespace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Candidate {
    /// A legal label.
    Label(String),
    /// This step gives no legal label; the next one may.
    Unusable,
    /// No step is left.
    Exhausted,
}

/// The labels of one namespace. Each step is worked out when asked for, so
/// a large set of namespaces does not keep its words in memory.
#[derive(Debug, Clone, Copy)]
pub(super) struct Candidates<'a> {
    namespace: &'a str,
}

impl<'a> Candidates<'a> {
    /// The steps after the segments: host + segments, host + every segment,
    /// whole host + every segment.
    const HOST_STEPS: usize = 3;

    pub(super) const fn of(namespace: &'a str) -> Self {
        Self { namespace }
    }

    /// The label of readable step `step`, counting from 0.
    pub(super) fn readable(self, step: usize) -> Candidate {
        let shape = NamespaceShape::of(self.namespace);
        let meaningful = self.meaningful();
        let count = meaningful.len();
        if step < count {
            return Self::finish(&meaningful[count - 1 - step..].join("-"));
        }
        if step >= count + Self::HOST_STEPS {
            return Candidate::Exhausted;
        }
        let host = shape.naming_host();
        let host = if step + 1 == count + Self::HOST_STEPS {
            host.and_then(Host::whole)
        } else {
            host.and_then(Host::main_label)
        };
        let segments = if step == count {
            meaningful
        } else {
            shape
                .segments()
                .map(Word::of)
                .filter_map(Word::into_text)
                .collect()
        };
        let label: Vec<String> = host.into_iter().chain(segments).collect();
        Self::finish(&label.join("-"))
    }

    /// The first legal readable label, or the digest label of a namespace
    /// that has none.
    pub(super) fn first_label(self) -> String {
        self.first_readable()
            .unwrap_or_else(|| self.with_digest(PrefixRules::NAMELESS, Digest::SHORT))
    }

    /// What a digest is appended to when readable labels do not help: the
    /// label with the main label of the host, which says most in few words.
    pub(super) fn stem(self) -> String {
        match self.readable(self.meaningful().len()) {
            Candidate::Label(label) => label,
            _ => self
                .first_readable()
                .unwrap_or_else(|| PrefixRules::NAMELESS.to_owned()),
        }
    }

    /// The segments that carry meaning, the last
    /// [`PrefixRules::MAX_SEGMENTS`] of them.
    fn meaningful(self) -> Vec<String> {
        // bounded: the segments of one namespace.
        let mut meaningful: Vec<String> = NamespaceShape::of(self.namespace)
            .segments()
            .map(Word::of)
            .filter(Word::is_meaningful)
            .filter_map(Word::into_text)
            .collect();
        let surplus = meaningful.len().saturating_sub(PrefixRules::MAX_SEGMENTS);
        meaningful.drain(..surplus);
        meaningful
    }

    fn first_readable(self) -> Option<String> {
        (0..)
            .map(|step| self.readable(step))
            .take_while(|candidate| *candidate != Candidate::Exhausted)
            .find_map(|candidate| match candidate {
                Candidate::Label(label) => Some(label),
                _ => None,
            })
    }

    /// `stem`, `-`, and the first `digits` digits of the namespace's digest.
    pub(super) fn with_digest(self, stem: &str, digits: usize) -> String {
        let digest = Digest::of(self.namespace).0;
        format!("{stem}-{}", &format!("{digest:016x}")[..digits])
    }

    /// Make `text` a legal label.
    pub(super) fn finish(text: &str) -> Candidate {
        let label = text
            .trim_start_matches(|c| !CharClass::is_base(c))
            .trim_end_matches('.');
        if label.is_empty() || label.starts_with(PrefixRules::RESERVED_START) {
            Candidate::Unusable
        } else {
            Candidate::Label(label.to_owned())
        }
    }
}

/// The FNV-1a 64-bit hash: small, and defined for good, unlike the hashers
/// of the standard library. Labels do not rely on it being hard to collide.
pub(super) struct Digest(u64);

impl Digest {
    /// Digits of the first digest label.
    pub(super) const SHORT: usize = 8;
    /// Digits of the second digest label: all of them.
    pub(super) const LONG: usize = 16;

    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    fn of(text: &str) -> Self {
        Self(text.bytes().fold(Self::OFFSET, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(Self::PRIME)
        }))
    }
}
