# iri-namespace

[![Crates.io](https://img.shields.io/crates/v/iri-namespace.svg)](https://crates.io/crates/iri-namespace)
[![Downloads](https://img.shields.io/crates/d/iri-namespace.svg)](https://crates.io/crates/iri-namespace)
[![Documentation](https://docs.rs/iri-namespace/badge.svg)](https://docs.rs/iri-namespace)
[![CI](https://github.com/legra-ai/iri-namespace/actions/workflows/ci.yml/badge.svg)](https://github.com/legra-ai/iri-namespace/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/legra-ai/iri-namespace)

Validated namespace, prefix, and CURIE types for RDF and related syntaxes.

`iri-namespace` provides the small type layer between an IRI parser and
applications that need to declare prefixes or abbreviate terms. It does not
contain a vocabulary registry: callers provide their own namespace IRIs and
prefix names.

## Why this crate

Namespace handling is easy to make stringly typed:

- a namespace without a trailing `#`, `/`, or URN `:` cannot safely receive a
  local name;
- a prefix containing `:` is not a valid XML `NCName`;
- each RDF-adjacent syntax has a different prefix declaration spelling;
- owned values are often copied even when a borrowed view would be enough.

This crate makes those invariants explicit while keeping storage generic:

- `Namespace<T>` stores an RFC 3987 IRI and a namespace role;
- `Prefix<T>` validates an XML `NCName`;
- `PrefixedNamespace<T>` combines the two and renders declarations or CURIEs;
- `Namespace<&str>` and `Prefix<&str>` provide zero-copy borrowed views;
- `Namespace<String>` supports runtime-owned values.

## Quick start

```rust
use iri_namespace::{
    CurieSyntax,
    Namespace,
    NamespaceKind,
    Prefix,
    PrefixSyntax,
    PrefixedNamespace,
};

let namespace = Namespace::known(
    "https://example.org/vocab#",
    NamespaceKind::Ontology,
);
let prefix = Prefix::known("ex");
let binding = PrefixedNamespace::new(namespace, prefix);

assert_eq!(
    binding.declaration(PrefixSyntax::Sparql),
    "PREFIX ex: <https://example.org/vocab#>",
);
assert_eq!(
    binding.curie("Person", CurieSyntax::Turtle),
    "ex:Person",
);
```

`Namespace::known` and `Prefix::known` are intended for compile-time-known
values. They fail immediately if a constant is invalid. Runtime values use
the fallible constructors:

```rust
use iri_namespace::{Namespace, NamespaceKind, Prefix};
use iri_rfc3987::Iri;

let namespace = Namespace::try_new(
    Iri::<String>::known("https://example.org/runtime/"),
    NamespaceKind::Resource,
)?;
let prefix = Prefix::try_new("runtime".to_owned())?;

assert_eq!(namespace.as_str(), "https://example.org/runtime/");
assert_eq!(prefix.as_str(), "runtime");
# Ok::<(), iri_namespace::NamespaceError>(())
```

## Namespace invariants

`Namespace::try_new` accepts HTTP-style namespace IRIs ending in `#` or `/`,
and URN-scheme namespace IRIs ending in `:`. A bare IRI can be normalized with
`Namespace::from_iri_normalising`, which appends `#` exactly once.

`NamespaceKind` records whether a namespace represents an ontology, shape,
datatype, or resource role. Its `is_t_box` and `is_a_box` helpers expose the
coarse terminology-versus-instance partition without requiring a registry or
global mutable state.

## Prefix and CURIE rendering

`PrefixSyntax` renders one declaration in the syntax selected by the caller:

| Syntax | Output for `ex` and `https://example.org/vocab#` |
| --- | --- |
| `Sparql` | `PREFIX ex: <https://example.org/vocab#>` |
| `Turtle` / `TriG` | `@prefix ex: <https://example.org/vocab#> .` |
| `JsonLd` | `"ex": "https://example.org/vocab#"` |
| `RdfXml` | `xmlns:ex="https://example.org/vocab#"` |

`CurieSyntax::NTriples` and `CurieSyntax::NQuads` deliberately emit a full
IRI in angle brackets because those line syntaxes do not support prefix
declarations.

## Prefix maps and per-syntax prefixed names

`PrefixMap` is the one home for prefix logic across RDF and OWL syntaxes:
an ordered, typed map from `PrefixLabel` (empty or `NCName`) to namespace
IRI, with typed duplicate handling (`RedeclarationPolicy::Reject` or
`Replace`, reported as `Declaration`), expansion of prefixed names, and
abbreviation of IRIs for a chosen `NameSyntax`.

```rust
use iri_namespace::{NameSyntax, PrefixLabel, PrefixMap, RedeclarationPolicy};
use iri_rfc3987::Iri;

let mut map = PrefixMap::new(RedeclarationPolicy::Reject);
map.declare(
    PrefixLabel::try_new("ex".to_owned())?,
    Iri::parse_owned("http://example.org/".to_owned()).map_err(|(e, _)| e)?,
)?;
let iri = Iri::parse("http://example.org/a/b")?;
assert_eq!(map.abbreviate(&iri, NameSyntax::Turtle).render(NameSyntax::Turtle), "ex:a\\/b");
assert_eq!(
    map.abbreviate(&iri, NameSyntax::OwlManchester).render(NameSyntax::OwlManchester),
    "<http://example.org/a/b>",
);
assert_eq!(map.expand_prefixed_name("ex:a\\/b", NameSyntax::Turtle)?.as_str(), "http://example.org/a/b");
# Ok::<(), Box<dyn std::error::Error>>(())
```

| `NameSyntax` | Local-name grammar (`LocalGrammar`) | Notes |
| --- | --- | --- |
| `Turtle`, `TriG`, `Sparql` | `PnLocal`: SPARQL 1.1 `PN_LOCAL` with `PLX` | `\` escapes removed on expansion; `%XX` kept verbatim |
| `OwlFunctional`, `OwlManchester`, `OwlXml`, `OwlJson` | `PnLocalSparql10`: SPARQL 1.0 `PN_LOCAL` | OWL 2 references SPARQL 1.0 `PNAME_LN`: no escapes, never empty |
| `RdfXml` | `NcName` | no escapes; `QNameSplit` finds an element-name split, or reports that none exists |
| `JsonLd` | `JsonLdSuffix` | `@prefix` flag / gen-delim rule (§4.4); shortest compact IRI wins |
| `Rdfa`, `RdfaSafeCurie` | `CurieReference` (`irelative-ref`) | safe CURIEs render as `[p:l]` |
| `NTriples`, `NQuads` | none | always full IRIs |

`StandardPrefix::of(syntax)` lists the prefixes a syntax binds without a
declaration (`rdf`, `rdfs`, `xsd` and `owl` in the OWL 2 text syntaxes and
OWL/JSON), and `PrefixMap::with_standard_prefixes` starts from them.

Abbreviation binary-searches the declared namespaces, kept as binding
indices sorted by namespace over the bindings' own text (four bytes per
prefix; labels sit in an `FxHash` table of the same width), and climbs to
shorter matches by searching again for the common prefix
(`cargo bench --bench abbreviate`). It returns an `Abbreviation`:
`Prefixed`, `Relative` (against the map's base IRI, where the syntax allows
relative IRIs), or `Full` with a typed `FullIriReason`. The map does no I/O
and holds no global state, so streaming readers and writers each own one.

## Many IRIs in one document

`Abbreviator` is for the writer of a document. It owns a `PrefixMap` and gives the
results of `PrefixMap::abbreviate_str`, but remembers the last few namespaces and full
IRIs, so that most names need no search. What it holds has a fixed limit: four
namespaces and four IRIs. `append_name` puts a name right into the text of the writer.
A writer that declares prefixes as it goes, has a limit for them, or makes them up
decides with a `PrefixAdmission` which ones it uses.

## Names as rdf-toolkit writes them

`RdfToolkitPrefixes` abbreviates IRIs as [rdf-toolkit](https://github.com/edmcouncil/rdf-toolkit)
2.0 does in RDF/XML with a DTD subset, for writers whose output must have the
same bytes. Its rules differ from `NameSyntax::RdfXml` in a few places, which
its documentation lists. Where rdf-toolkit's abbreviation would stand for
another IRI, the result is a typed error.

## One place to split, abbreviate and name

A tool that writes a canonical form needs the same answer everywhere to three
questions: where is an IRI divided, when is it written in full, and what is a
namespace called that nobody declared a prefix for?

**Where an IRI is divided.** `IriSplit` divides after the last `#`, or else
after the last `/`. An IRI is written in full, with a typed `FullIriReason`,
when it has neither (`urn:uuid:…`, `mailto:…`), when nothing follows the
separator (the IRI is itself a namespace), or when the local name needs a
backslash or percent escape in Turtle. `PrefixMap::abbreviate_with` applies
this with `AbbreviationPolicy::SplitAtSeparator`. `PrefixMap::abbreviate` is
unchanged: it uses the longest declared namespace and escapes where it can.

**Which prefix a namespace gets.** `PrefixResolver` asks the tables in this
order:

1. the prefixes that the input document itself declares;
2. the nearest `.namespaces` table of the project;
3. the tables of the directories above it, nearer ones first;
4. the table built into the tool;
5. a generated prefix.

A prefix that one source declares is passed over in every later source, and the
namespace that has it there goes on to its next source. A declared prefix is
never changed. The caller passes the tables in; the crate reads no files.
`PrefixPrecedence::ProjectFirst` puts the project tables before the document,
so that all documents of a project use the same prefixes.

```rust
use iri_namespace::{AbbreviationPolicy, NameSyntax, NamespacesTable, PrefixResolver};
use iri_rfc3987::Iri;

let project: NamespacesTable = "acme https://data.acme.org/ns/\n".parse()?;
let terms = [
    "https://data.acme.org/ns/Order",
    "https://spec.edmcouncil.org/fibo/ontology/FND/Utilities/Analytics/Mean",
    "http://example.org/2024/v2/parties#Buyer",
];

let mut resolver = PrefixResolver::new();
resolver.declare_project([&project]); // nearest first
for term in terms {
    // An error says why a term is written in full and needs no prefix.
    let _ = resolver.require_for(&Iri::parse(term)?);
}
let prefixes = resolver.resolve().to_prefix_map();

let written: Vec<String> = terms
    .iter()
    .map(|term| {
        let term = Iri::parse(*term).expect("checked above");
        prefixes
            .abbreviate_with(&term, NameSyntax::Turtle, AbbreviationPolicy::SplitAtSeparator)
            .render(NameSyntax::Turtle)
    })
    .collect();
assert_eq!(written, ["acme:Order", "analytics:Mean", "parties:Buyer"]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

**How a prefix is generated.** The last path segment that carries meaning is
used, in lower case, with a hyphen between the words of a name in mixed case.
Versions, dates and the words `ontology`, `ns`, `vocab`,
`schema`, `core`, `terms` and `def` are passed over. If nothing is left, the
main label of the host name is used.

| Namespace | Prefix |
| --- | --- |
| `https://example.com/vocab/shipping/` | `shipping` |
| `https://spec.edmcouncil.org/fibo/ontology/FND/Utilities/Analytics/` | `analytics` |
| `https://data.acme.org/ns/` | `acme` |
| `http://example.org/2024/v2/parties#` | `parties` |
| `http://example.org/MetadataFBCDebtAndEquities/` | `metadata-fbc-debt-and-equities` |

When namespaces want the same prefix, each of them takes in the next segment
to its left (`utilities-analytics`, `loans-general-analytics`) and then the host
(`acme-shipping`). A digest is added only when nothing readable tells them
apart. The order in which namespaces are presented makes no difference. The
exact rules are frozen, because they decide the bytes of a canonical form; the
documentation of `PrefixRules` is the one place that states them.

**One namespace at a time.** A writer that streams cannot wait until it knows all
namespaces. `PrefixNamer` gives each one the first label of the same steps that
is still free, so there the order does matter.

**What is reported.** `PrefixResolution::findings` lists prefixes that two
namespaces claim, and namespaces that are almost equal to a known one: `http`
or `https`, `#` or `/` at the end or neither, `www.` or not, letter case of the
host. A namespace that keeps a declared prefix is not reported because a weaker
source, such as the built-in table, has another one for it. The IRI is never
changed. A generated prefix shows the difference:
`https://www.w3.org/2004/02/skos/core#` becomes `skos-https` when the `http`
one is known as `skos`.

**Namespaces that are only linked to.** `PrefixResolver::offer_for` is for an
IRI that is not a term of a vocabulary, such as a web page. Its namespace gets
a prefix if a table declares one, and otherwise stays as it is: no prefix is
generated and nothing is reported.

**The built-in table** is `BuiltInPrefixes`: well-known vocabularies, mostly
from the initial context of `RDFa` Core.

**The order of a prefix block** is `PrefixLabel::block_order`: shorter
prefixes first, then by Unicode code point, so the empty prefix is first.

**The `.namespaces` file** of a project is read and written by
`NamespacesTable`, as text. A table that was not changed is written back byte
for byte. A malformed line is an error with its line number, and so are two lines
that give one prefix to different namespaces, or one context to different files.

```text
# A comment. A line is a prefix, white space and a namespace.
acme  https://data.acme.org/ns/

# A JSON-LD context, and the file with a local copy of it.
@context https://www.w3.org/ns/credentials/v2 contexts/credentials-v2.jsonld

# Paths to leave out; the tool decides what matches.
!vendor/**
```

**Cost.** Memory grows with the number of different namespaces, not of terms:
about 1 KB for each while prefixes are chosen. The time is `O(n log n)`, also
when every namespace wants the same prefix.

## Scope

This crate validates and formats namespace values. It does not provide:

- a table of well-known vocabularies, beyond the `rdf`, `rdfs`, `xsd` and `owl`
  of `StandardPrefix`: callers pass their own to `PrefixResolver`;
- RDF parsing, serialization, storage, or network I/O;
- vocabulary semantics beyond the namespace role carried by `NamespaceKind`.

## License

Licensed under either of:

- MIT license ([`LICENSE-MIT`](LICENSE-MIT) or <https://opensource.org/licenses/MIT>);
- Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>).

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in this crate by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
