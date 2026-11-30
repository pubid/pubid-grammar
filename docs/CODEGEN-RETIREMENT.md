# The mirror retirement plan (issue #158)

The order the hand mirrors retire flavor by flavor, and the gate each
must pass before its substrate joins `scripts/codegen/manifest`. The
split being applied is `docs/CODEGEN-SPEC.md`; the mechanics of the
gates are section 4 there. Nothing retires on faith: **byte parity is
the truth for every migrated surface**, and the five PFS parity suites
(etsi 24,718 rows etc.) stay byte-identical at every step.

## The gate (every flavor, every wave)

1. `rake codegen:emit` adds the flavor's substrate; emission is
   byte-stable (`rake codegen:check`).
2. The TS scaffold runs green through the pinned pubid-ts: corpus byte
   parity (frozen trees + bounds), embedded smoke, rejects, and the
   hand-mirror differential over every corpus row.
3. The consumer's full conformance stays byte-identical with the
   pre-migration totals (the flavor's corpus runner: hash + human +
   urn; the URN parity fixture; the PFS suites untouched).
4. The consumer PR retires the hand surface in the same change that
   vendors the substrate — the hand grammar file deletes, the hand
   module imports the substrate and keeps only the documented semantic
   delta.

## Wave 1 — the proof pair (done)

`evs`, `amca`: the smallest hand grammars, clean flavors (no pending
ledger rows). Both substrates are committed and gated here; evs's hand
mirror is fully migrated in pubid-ts (the hand `grammar.ts` deleted,
the supplement delta re-wired to the artifact's declared captures —
which surfaced a real wire divergence: the hand grammar invented a
unified `na_separator` capture the artifact spells as
`supp_plus`/`supp_slash`/`supp_space`).

## Wave 2 — the small hand grammars

`api arxiv ashrae asme astm cie csa gost iala` — hand `grammar.ts`
re-transcriptions with small capture sets and little render semantics.
One PR per flavor or small batches; each lands with its differential
receipts. Expect more wire divergences like evs's: every one is a hand
grammar that drifted from the artifact, which is the retirement working
as intended — the artifact wins, the corpus decides.

## Wave 3 — the composed spines

`cen_cenelec` before its dependents: `evs`'s adopted subtree routes to
the CEN builder, so CEN's substrate lands first and evs re-vendors.
Then `idf` (the ISO twin face), `bsi` (+ `bsi_pfs` re-vendor), `etsi`
(+ `etsi_pfs`). The PFS-composed flavors already have parity suites —
their substrates must not move a byte of them.

## Wave 4 — the big semantics

`itu jis iec bipm oiml nist ieee iso` — the largest hand grammars and
the heaviest semantic layers (typed stages, dual-perspective laws,
worker entries, the F6 render spec). These land last and per-flavor:
`iso` is the terminal migration because it is the only flavor whose
artifact declares `render` + `derive` today — its substrate carries the
executable renderer (M3/M4) and the hand render retires against the
full corpus.

## Wave 5 — the corpus-mode flavors

The ~30 flavors with no grammar implementation (corpus-mode lookup
today) adopt the substrate as their FIRST parse lane — substrate +
materialize replaces the lookup tier, gated by the same conformance
rows plus the ledger (`conformance/pending.yaml`). Each needs a corpus
round before it joins the manifest.

## The Rust side

pubid-rs's nine implemented flavors (`doi isbn iana oasis xsf un ogc
ietf w3c`) migrate their hand bound-extraction to the emitted
`<flavor>_substrate.rs` (M2 + M5) with their corpus checker green; new
RS flavors are born on the substrate. The RS manifest grows with the
TS manifest, flavor for flavor.

## The end state

`scripts/codegen/manifest` carries every flavor; no consumer repo
re-transcribes a grammar; a grammar change regenerates the mirrors
(`rake codegen:emit`) and the differential + corpus gates prove parity
before anything merges. The hand files that remain are the documented
semantic deltas of `docs/CODEGEN-SPEC.md` section 3 — nothing else.
