# pubid-grammar

The language-independent grammar home for **pubid**: formal grammars in
parsanol syntax, exported artifacts, capture schemas, conformance corpora,
and binding specs.

One grammar. One engine (parsanol). N language models.

```
pubid-grammar (this repo — the CONTRACT)
├── grammars/<flavor>.parg         PARG sources — the contract (see TODO/9)
├── grammars/<flavor>.json       exported artifacts (versioned, checksummed)
├── tables/                      data tables referenced by alt from_table
├── schemas/<flavor>.schema.json capture schema (derived)
├── corpora/<flavor>/            inputs + expected parsanol trees + model JSON
├── bindings/<flavor>/           per-language binding specs
└── TODO.parsanol-grammar/       the work plan, milestone by milestone
```

Consumers:

| consumer | language | engine | reads |
|---|---|---|---|
| `pubid` (monorepo gem) | Ruby | parsanol-ruby walker | artifacts + binding specs |
| `pubid-ts` | TypeScript | @parsanol/wasm | artifacts + binding specs |
| `pubid-rs` (later) | Rust | parsanol-rs | artifacts + binding specs |

## The contract

- A grammar change = a PR here = a versioned artifact release. Consumer
  binding specs are validated against the capture schema in their own CI.
- The artifact is the ONLY parsing input: consumers never re-transcribe
  rules. The Ruby DSL sources exist so rules may be *computed* at build
  time (stage lists, dash variants, longest-first orderings); the export
  bakes the computed result.
- String semantics: see TODO.parsanol-grammar/6 — composition that must
  agree across languages (KV/XML/URN/render) is data or engine-owned;
  only object lifecycle and API ergonomics are language-specific.
- Render coverage is `iso`-only today: the codegen substrates under
  `codegen/{ts,rs}/` carry the parse/bindings lane for every flavor, while
  `render` declarations exist for `iso` alone (`dashboard.md`, the
  `render` column). Render semantics stay hand-written per engine
  ([docs/CODEGEN-SPEC.md](docs/CODEGEN-SPEC.md) § 3), so porting a flavor
  to another engine still means hand-porting its renderer; more render
  declarations shrink that work (pubid-grammar#199).

## Milestones

See `TODO.parsanol-grammar/0-scope-repositories.md` through
`9-pg-language.md`, in order. The engine prerequisites (milestone 1)
are tracked partly in parsanol-rs/parsanol-ruby.

## Adding a flavor

[docs/ADD-A-FLAVOR.md](docs/ADD-A-FLAVOR.md) is the end-to-end
checklist: grammar and capture self-tests, the bake and contracts regen,
the conformance gates, the Ruby flavor, the corpus round, the TypeScript
mirror and the release rhythm.
