//! [`LabelAssigner`] — giving every namespace a label of its own.

use std::collections::{BTreeMap, BTreeSet};

use super::candidate::{Candidate, Candidates, Digest};

/// A namespace on its way through the steps of
/// [`PrefixRules`](super::PrefixRules).
#[derive(Debug, Clone)]
pub(crate) struct Climber<'a> {
    namespace: &'a str,
    /// A fixed readable label, for a namespace named after another one.
    fixed: Option<String>,
    next: Step,
}

/// The step a [`Climber`] takes next.
#[derive(Debug, Clone, Copy)]
enum Step {
    /// A readable label, counting from 0.
    Readable(usize),
    /// The label with a digest of this many digits.
    Digest(usize),
    /// None: only a number is left.
    Number,
}

impl<'a> Climber<'a> {
    /// A namespace that is named after its own words.
    pub(crate) const fn new(namespace: &'a str) -> Self {
        Self {
            namespace,
            fixed: None,
            next: Step::Readable(0),
        }
    }

    /// A namespace that is named after `label` and the words that tell it
    /// apart. A `label` that no syntax-neutral prefix can start with is
    /// replaced by the namespace's own first label.
    pub(crate) fn beside(namespace: &'a str, label: &str, words: &str) -> Self {
        let named = match Candidates::finish(&label.to_lowercase()) {
            Candidate::Label(label) => label,
            _ => Candidates::of(namespace).first_label(),
        };
        Self {
            namespace,
            fixed: Some(format!("{named}-{words}")),
            next: Step::Readable(0),
        }
    }

    fn readable(&self, step: usize) -> Candidate {
        match &self.fixed {
            None => Candidates::of(self.namespace).readable(step),
            Some(label) if step == 0 => Candidate::Label(label.clone()),
            Some(_) => Candidate::Exhausted,
        }
    }

    fn with_digest(&self, digits: usize) -> String {
        let candidates = Candidates::of(self.namespace);
        let stem = self.fixed.clone().unwrap_or_else(|| candidates.stem());
        candidates.with_digest(&stem, digits)
    }

    /// The label of this step, moving on to the next; `None` past the last.
    fn climb(&mut self) -> Option<String> {
        loop {
            match self.next {
                Step::Readable(step) => {
                    self.next = Step::Readable(step + 1);
                    match self.readable(step) {
                        Candidate::Label(label) => return Some(label),
                        Candidate::Unusable => {}
                        Candidate::Exhausted => self.next = Step::Digest(Digest::SHORT),
                    }
                }
                Step::Digest(digits) => {
                    self.next = if digits == Digest::SHORT {
                        Step::Digest(Digest::LONG)
                    } else {
                        Step::Number
                    };
                    return Some(self.with_digest(digits));
                }
                Step::Number => return None,
            }
        }
    }
}

/// Hands out labels, each once.
///
/// Every namespace takes at most a fixed number of steps, and each step
/// costs a search in a sorted map, so `n` namespaces cost `O(n log n)`
/// however many of them want the same label. Memory is one label per
/// namespace and one per declared prefix.
#[derive(Debug, Default)]
pub(crate) struct LabelAssigner {
    /// Labels nobody may get, in lower case.
    taken: BTreeSet<String>,
}

impl LabelAssigner {
    pub(crate) fn new<'l>(declared: impl IntoIterator<Item = &'l str>) -> Self {
        Self {
            taken: declared.into_iter().map(str::to_lowercase).collect(),
        }
    }

    /// Nobody gets `label` from now on.
    pub(crate) fn take(&mut self, label: &str) {
        self.taken.insert(label.to_lowercase());
    }

    /// Give each of `climbers`, whose namespaces are distinct, a label. The
    /// labels count as taken in a later call.
    pub(crate) fn assign<'a>(
        &mut self,
        mut climbers: Vec<Climber<'a>>,
    ) -> BTreeMap<&'a str, String> {
        let mut holders: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        let mut unlabelled = Vec::new();
        let mut moving: Vec<usize> = (0..climbers.len()).collect();
        while !moving.is_empty() {
            let mut arrived = BTreeSet::new();
            for climber in moving.drain(..) {
                match climbers[climber].climb() {
                    Some(label) => {
                        holders.entry(label.clone()).or_default().push(climber);
                        arrived.insert(label);
                    }
                    None => unlabelled.push(climber),
                }
            }
            for label in arrived {
                if (self.taken.contains(&label) || holders[&label].len() > 1)
                    && let Some(clashing) = holders.remove(&label)
                {
                    moving.extend(clashing);
                }
            }
        }
        let mut labels = BTreeMap::new();
        for (label, holder) in holders {
            self.taken.insert(label.clone());
            labels.extend(
                holder
                    .iter()
                    .map(|&at| (climbers[at].namespace, label.clone())),
            );
        }
        self.number(unlabelled.into_iter().map(|at| &climbers[at]), &mut labels);
        labels
    }

    /// The last step: numbers, in namespace order.
    fn number<'a: 'c, 'c>(
        &mut self,
        climbers: impl Iterator<Item = &'c Climber<'a>>,
        labels: &mut BTreeMap<&'a str, String>,
    ) {
        let mut climbers: Vec<_> = climbers.collect();
        climbers.sort_unstable_by_key(|climber| climber.namespace);
        let mut next: BTreeMap<String, usize> = BTreeMap::new();
        for climber in climbers {
            let stem = climber.with_digest(Digest::LONG);
            let number = next.entry(stem.clone()).or_insert(2);
            let label = loop {
                let label = format!("{stem}-{number}");
                *number += 1;
                if self.taken.insert(label.clone()) {
                    break label;
                }
            };
            labels.insert(climber.namespace, label);
        }
    }
}
