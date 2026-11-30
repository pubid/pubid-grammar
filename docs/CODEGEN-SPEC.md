# The emission spec: grammar → engine codegen (issue #158)

The grammars are the SSOT. This spec inventories, per surface, what a
generator may emit from the baked artifact and the corpus **without any
flavor-specific knowledge**, and what stays hand-written because it is
genuinely semantic. It is decided from the ports that exist today:
the pubid-ts flavor modules (50 `src/flavors/<key>/index.ts`, 23
`model.ts`, 18 hand-transcribed `grammar.ts`) and the pubid-rs
`pubid-core` modules (9 flavors).

The rule that makes a surface mechanical: **two engineers reading only
the artifact (+ corpus + tables) must produce the same emitted text.**
Everything that needs a judgment call the artifact does not carry is
semantic and stays hand-written, with its law documented here.

## 1. What the artifact already carries

Every baked `artifacts/<flavor>.json` (55 flavors carry binding data)
ships the emission inputs:

| envelope key | carries | emitted surface |
|---|---|---|
| `grammar` / `version` / `edition` / `checksum` | identity + freshness | the substrate header + load assertion |
| `entries.<e>.root` + `entries.<e>.grammar` | the parse tree (atoms, `Named` captures, rule entities) | the parse lane (M1) |
| `entries.<e>.bindings` | capture → path, type, cardinality, preprocess | the binding/wire-key table (M2) |
| `render.<face>` | the F6 render spec (`cond`/`field`/`literal` tree) — declared per flavor (iso today) | the renderer face order (M3) |
| `derive.urn` | the URN template (`urn:iso:std:{number_with_part}:{date}`) — declared per flavor | the URN schema atom (M4) |
| `tests` | the embedded accept/reject/example rows | the smoke scaffold (M5a) |
| `lint.order_warnings` | ordered-choice advisories | emitted as substrate documentation, never silently |
| `corpora/<flavor>/corpus.json` | the native engine's `parsanol_tree` + `bound` + `bound_hash` per case, accepts and rejects | the conformance scaffold (M5b) |

PFS-composed flavors (`<org>_pfs`) additionally carry the declared
slug/MR-segment hooks through their compiled definition
(`definitions/<org>.pfs`) — the Ruby side already emits that surface
(`lib/pubid/grammar/pfs/ruby_generator.rb`); the TS/RS emitters read the
same declarations (M6).

## 2. Mechanical — the generator emits, byte-provably

### M1. The parse lane

The hand mirror's worst offender: `pubid-ts/src/flavors/<key>/grammar.ts`
re-transcribes the `.parg` into TS combinators — 18 flavors carry a
second grammar that can drift. The artifact is the only parsing input
(the repo's own contract, `docs/ADD-A-FLAVOR.md`), so the substrate does
not re-transcribe: it loads the baked artifact and parses through the
engine runtime (`parsanol` wasm for TS, `parsanol-rs` for Rust), then
binds. Emitted:

- the artifact load + checksum/freshness assertion;
- `parse(input) → parsanol_tree / bound` per entry (`default_entry`,
  or a named entry);
- the reject path (throw/`Err`) with the engine's own failure.

Proof: every `corpora/<flavor>/corpus.json` case must reproduce the
frozen `parsanol_tree` and `bound` (the cross-engine corpus gate
already asserts this row-for-row — the substrate inherits it).

### M2. The binding table → wire keys

From `entries.<e>.bindings` (capture → path, type, cardinality,
preprocess) the generator emits, per entry:

- the ordered capture table (`CAPTURES`) and the ordered wire-key table
  (`WIRE_KEYS`) — order is the artifact's declaration order;
- the mechanical `boundToWire` flatten: a bound map whose scalar leaves
  ride their declared `path`s, nested wrappers recursing, preprocess
  hooks referenced by name (the hook body stays hand/registry-side —
  the *wiring* is mechanical, the *function* is not);
- the typed field map (TS interface / Rust struct fields) for the
  substrate layer.

Semantic residue: which wire keys the **canonical hash** keeps or
default-drops (`separator` rides only when `" "`, `separator` absent
when `"-"` in evs) is a model decision the artifact does not declare
today. Until a flavor declares canonical-hash rules in its binding
envelope, the curated hash stays hand-side and the emitted table names
it as the delta point.

### M3. The render-face order

Where `render.<face>` is declared (iso, the F6 spec of #116), the
`cond`/`field`/`literal` tree **is** the renderer: the generator emits
the face sequence verbatim, including join literals and conditions.
Where it is not yet declared, the generator emits the **capture order**
of the entry's root rule as the `RENDER_FACES` ordering table plus the
explicit hand hook (`renderSpelling`) that owns every join choice.

Semantic residue: spelling-only facets (facets keep their spelling on
render and are skipped by equality — the #469 dual-perspective law),
stage-spelling choices (`Amd.` vs `Amd 1`, spaced `/FDAM 1` draft faces
vs glued `/AMD1`), and decode-away tokens re-rendered canonically
(`Am1` → `/Amd`) are render *values*, not face *order* — they stay in
the hand hook until the flavor declares them.

### M4. The URN schema atoms

Where `derive.urn` is declared, the template (`urn:iso:std:{field}:…`)
is emitted with its segment order and slug case rules. Where a flavor
declares none, the substrate emits `URN: declared-absent` and the hand
module owns composition. The `urn:pubid:` codec slug table
(pubid-urn #162, byte parity at 99,686 rows) is generated from the Ruby
side already; the per-flavor segment atoms follow M4.

Semantic residue: flavor-specific URN compositions that branch on
shape (evs's `urn:evs:en:<cen-urn-suffix>` adoption routing, the
`plus` segment for `+` separators) stay hand until declared.

### M5. The test scaffolds

Two layers, both emitted:

- **M5a (smoke)** — `tests` from the artifact: accept/reject rows as
  assertions, `example` rows as bound-capture assertions.
- **M5b (conformance)** — `corpora/<flavor>/corpus.json`: every accept
  case asserts tree + bound parity through the substrate; every reject
  case asserts the throw. Generated as a runnable test module per
  flavor, wired into the harness.

The curated testsuite rows (`pubid-testsuite/tests/<flavor>/*.yaml`,
canonical hash + human + urn) are the *semantic* expectations: they
pin the hand delta. The differential harness (section 4) compares the
generated substrate's outputs against them and reports — it does not
regenerate them.

### M6. The slug tables (PFS-composed flavors)

The `.pfs` declarations carry MR-slug segment hooks; the generator
emits the slug segment tables for TS/RS the way
`pfs/ruby_generator.rb` already emits them for Ruby. Coverage grows
with the PFS fleet; a coded flavor without declarations is M6-absent.

## 3. Semantic — hand-written, with the law documented

These never emit. The generator's job is to make the hand file *small*,
not to guess:

1. **Dual-perspective laws** (#469): IEEE/ISO vs ISO/IEEE, ISO|IDF vs
   IDF|ISO — each org assigns its own identifier; no canonical form, no
   routing, no normalization. lives in the model + render layers.
2. **Spelling-only render facets**: facets keep spelling on render,
   equality skips them (the facet law). `(E)` positions, language
   spellings, stage abbreviations.
3. **Peels and routing**: pre-parse peels (evs's trailing language
   code — the CEN spine is greedy over it), cross-flavor routing (evs
   `adopted` → the CEN builder as data; the TS-adopted type strip),
   post-parse re-compositions. These are *judgments about inputs*, not
   facts about the grammar.
4. **Equality and canonical-hash curation**: `equalityIgnored`
   attribute sets, default-dropping in the canonical hash, `_type`
   polymorphic tags — model decisions, declared today only in the hand
   models and pinned by the testsuite rows.
5. **URN parsers where undeclared**: `parseUrn` inversions of the
   generator (the reference's `urn_parser.rb`) — emitted only when the
   flavor's URN template + its inverse are both declared.

## 4. The substrate contract and the gates

Layout in this repo (generated, committed, deterministic — regeneration
is `rake codegen:emit`, drift fails like `contracts:check`):

```
codegen/ts/<flavor>/substrate.ts        M1+M2+M3+M4 tables, parse lane
codegen/ts/<flavor>/parity.test.ts      M5a/M5b scaffolds (node:test)
codegen/rs/<flavor>/<flavor>_substrate.rs         the same surface for pubid-rs
codegen/rs/<flavor>/<flavor>_substrate_tests.rs   the M5 scaffolds
```

A consumer adopts it as the **override-free layer**: the hand flavor
module imports the substrate and keeps only the semantic delta
(section 3). The hand files shrink to delta; nothing in the substrate
is overridden — a divergence is a spec bug or an artifact bug, never a
local patch.

Gates, in order:

1. **Corpus byte parity** — the emitted scaffolds run the substrate
   against `corpora/<flavor>/corpus.json`: every accept row reproduces
   the frozen `parsanol_tree` + `bound` + `bound_hash`; every reject
   row throws. Never loosened.
2. **Differential harness** — the substrate's bound/wire output is
   diffed against the *hand mirror at the pinned consumer ref* over the
   same rows; byte parity or the migration does not land.
3. **Consumer conformance** — the adopting flavor passes the consumer's
   full corpus runner (testsuite rows: hash + human + urn) unchanged.
   The five PFS parity suites (etsi 24,718 rows etc.) stay
   byte-identical.
4. **Determinism** — re-emitting is byte-stable for the same artifact;
   `rake codegen:check` fails on drift, the same discipline
   `contracts:check` applies to schemas/corpora.

## 5. The survey behind the split

| consumer | flavor modules | hand grammar re-transcriptions | artifact-backed |
|---|---|---|---|
| pubid-ts | 50 | 18 | 55 flavors' artifacts available |
| pubid-rs | 9 | 0 (parse through vendored artifacts) | same 55 |

The 18 TS re-transcriptions (`amca api ashrae asme astm bsi cen_cenelec
cie csa evs gost idf iec ieee iso itu nist oiml`) are the largest
mechanical debt: each is a second grammar that M1 retires. The RS side
already parses through vendored artifacts — its mechanical surface is
M2/M4 (the per-flavor bound-extraction and hash fields it still writes
by hand) plus M5.

Per-flavor proof order (simple → complex) and the retirement gate each
must pass live in `docs/CODEGEN-RETIREMENT.md`.
