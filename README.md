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

## Names as rdf-toolkit writes them

`RdfToolkitPrefixes` abbreviates IRIs as [rdf-toolkit](https://github.com/edmcouncil/rdf-toolkit)
2.0 does in RDF/XML with a DTD subset, for writers whose output must have the
same bytes. Its rules differ from `NameSyntax::RdfXml` in a few places, which
its documentation lists. Where rdf-toolkit's abbreviation would stand for
another IRI, the result is a typed error.

## Scope

This crate validates and formats namespace values. It does not provide:

- RDF, RDFS, OWL, XSD, or application-specific namespace constants;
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
