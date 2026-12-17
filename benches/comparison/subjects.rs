use crate::{
    corpus::{Corpus, Scale},
    ours::Ours,
    rivals::{Curie, Rudof, Sophia},
};

/// Which prefix map an operation uses.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Small,
    Large,
}

impl Size {
    pub fn scale(self, corpus: &Corpus) -> &Scale {
        match self {
            Self::Small => corpus.small(),
            Self::Large => corpus.large(),
        }
    }
}

/// A comparable operation: every subject of one operation gets the same
/// namespaces and inputs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    /// Declare every namespace of the large map; peak heap is the map.
    Build,
    /// IRI to prefixed name.
    Abbreviate(Size),
    /// Prefixed name to IRI.
    Expand(Size),
}

impl Operation {
    pub const ALL: [Self; 5] = [
        Self::Build,
        Self::Abbreviate(Size::Small),
        Self::Abbreviate(Size::Large),
        Self::Expand(Size::Small),
        Self::Expand(Size::Large),
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Build => "build-1000",
            Self::Abbreviate(Size::Small) => "abbreviate-16",
            Self::Abbreviate(Size::Large) => "abbreviate-1000",
            Self::Expand(Size::Small) => "expand-16",
            Self::Expand(Size::Large) => "expand-1000",
        }
    }

    fn size(self) -> Size {
        match self {
            Self::Build => Size::Large,
            Self::Abbreviate(size) | Self::Expand(size) => size,
        }
    }

    /// The items processed per run: namespaces declared or names handled.
    pub fn items(self, corpus: &Corpus) -> usize {
        match self {
            Self::Build => corpus.large().prefixes(),
            _ => corpus.items(),
        }
    }
}

/// The implementation under measurement.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Library {
    Ours,
    Curie,
    Rudof,
    Sophia,
}

impl Library {
    const ALL: [Self; 4] = [Self::Ours, Self::Curie, Self::Rudof, Self::Sophia];

    pub fn name(self) -> &'static str {
        match self {
            Self::Ours => "iri-namespace",
            Self::Curie => "curie",
            Self::Rudof => "prefixmap",
            Self::Sophia => "sophia_api",
        }
    }

    pub fn side(self) -> &'static str {
        match self {
            Self::Ours => "ours",
            _ => "competitor",
        }
    }
}

/// One measured (operation, library) pair.
#[derive(Clone, Copy)]
pub struct Subject {
    pub operation: Operation,
    pub library: Library,
}

/// A built map (and pre-parsed IRIs where a library takes typed IRIs),
/// prepared outside the measurement.
pub enum Input {
    Nothing,
    Ours(Ours),
    Curie(Curie),
    Rudof(Rudof),
    Sophia(Sophia),
}

impl Subject {
    pub fn all() -> impl Iterator<Item = Self> {
        Operation::ALL.into_iter().flat_map(|operation| {
            Library::ALL
                .into_iter()
                .map(move |library| Self { operation, library })
        })
    }

    /// The subject chosen by its index in `all()` through `BENCH_SUBJECT`.
    pub fn from_env() -> Option<Self> {
        let index: usize = std::env::var("BENCH_SUBJECT").ok()?.parse().ok()?;
        Self::all().nth(index)
    }

    pub fn label(self) -> String {
        format!("{} {}", self.operation.name(), self.library.name())
    }

    pub fn prepare(self, corpus: &Corpus) -> Input {
        if self.operation == Operation::Build {
            return Input::Nothing;
        }
        let scale = self.operation.size().scale(corpus);
        match self.library {
            Library::Ours => Input::Ours(Ours::build(scale)),
            Library::Curie => Input::Curie(Curie::build(scale)),
            Library::Rudof => Input::Rudof(Rudof::prepare(scale)),
            Library::Sophia => Input::Sophia(Sophia::prepare(scale)),
        }
    }

    /// Run once and return the number of namespaces declared, IRIs
    /// abbreviated or names expanded, plus the length of every result, so
    /// equivalent outputs give equal values.
    pub fn execute(self, input: &Input, corpus: &Corpus) -> usize {
        let scale = self.operation.size().scale(corpus);
        match (self.operation, input) {
            (Operation::Build, _) => match self.library {
                Library::Ours => Ours::build(scale).len(),
                Library::Curie => Curie::build(scale).len(),
                Library::Rudof => Rudof::build(scale).len(),
                Library::Sophia => Sophia::build(scale).len(),
            },
            (Operation::Abbreviate(_), Input::Ours(map)) => map.abbreviate(scale),
            (Operation::Abbreviate(_), Input::Curie(map)) => map.abbreviate(scale),
            (Operation::Abbreviate(_), Input::Rudof(map)) => map.abbreviate(),
            (Operation::Abbreviate(_), Input::Sophia(map)) => map.abbreviate(),
            (Operation::Expand(_), Input::Ours(map)) => map.expand(scale),
            (Operation::Expand(_), Input::Curie(map)) => map.expand(scale),
            (Operation::Expand(_), Input::Rudof(map)) => map.expand(scale),
            (Operation::Expand(_), Input::Sophia(map)) => map.expand(scale),
            _ => unreachable!("prepare supplies the matching input"),
        }
    }

    /// Run once without a prepared input.
    pub fn run(self, corpus: &Corpus) -> usize {
        self.execute(&self.prepare(corpus), corpus)
    }
}
