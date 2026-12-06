//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/iso.json (checksum
//! sha256:8cf8c1bb45643729f684e9ef19c7f55f74aba79c8bd8d677a52ec5d07a47f11a, source_hash 2592be7ff04c062628afc2f087ab4782809de23f9d889fc463a0fa52eb633c3f,
//! compiler_version 1.5.1.0).
//!
//! The M5b conformance scaffold: the corpus gate (every frozen
//! case re-parses to the native tree + bound map), the embedded
//! smoke, and the differential gate against the hand mirror.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import assert from "node:assert/strict";
import * as substrate from "./substrate.js";
import { PubidRuntime } from "../../../src/parg/runtime.js";
import { grammarImplementation } from "../../../src/flavors/index.js";

// The substrate is import-free (the vendor registers its
// engine); the harness registers the wasm artifact runtime
// here — the same wiring the vendored entry module does.
substrate.registerRuntime(() =>
  PubidRuntime.load(substrate.FLAVOR, substrate.ENTRY),
);

// Ruby's JSON.generate preserves insertion order; JS objects do
// not. Compare canonicalized trees so key order is not a drift
// signal (the corpus-parity.mjs convention).
const canon = (node: unknown): unknown => {
  if (Array.isArray(node)) return node.map(canon);
  if (node !== null && typeof node === "object") {
    const out: Record<string, unknown> = {};
    for (const key of Object.keys(node as object).sort()) {
      out[key] = canon((node as Record<string, unknown>)[key]);
    }
    return out;
  }
  return node;
};
const same = (a: unknown, b: unknown) =>
  JSON.stringify(canon(a)) === JSON.stringify(canon(b));
const brief = (value: unknown) => JSON.stringify(canon(value)).slice(0, 240);

// The corpora sit beside the artifacts dir (PARG_CORPORA_DIR
// overrides; the sibling pubid-grammar checkout is the default).
const artifactsDir = PubidRuntime.artifactsDir();
const corporaDir =
  process.env["PARG_CORPORA_DIR"] ?? join(artifactsDir, "..", "corpora");

interface CorpusCase {
  input: string;
  kind: string;
  parsanol_tree?: unknown;
  bound?: unknown;
  bound_hash?: string;
}
interface Corpus {
  grammar: string;
  artifact_checksum: string;
  cases: CorpusCase[];
}

const corpusPath = join(corporaDir, substrate.FLAVOR, "corpus.json");
const corpus: Corpus | undefined = existsSync(corpusPath)
  ? (JSON.parse(readFileSync(corpusPath, "utf8")) as Corpus)
  : undefined;

const impl = grammarImplementation(substrate.FLAVOR);

test(
  `${substrate.FLAVOR}: artifact loads with the pinned freshness envelope`,
  () => {
    assert.equal(substrate.ARTIFACT_CHECKSUM.length > 0, true);
    assert.ok(substrate.SOURCE_HASH, "source_hash must be present");
    assert.ok(substrate.COMPILER_VERSION, "compiler_version must be present");
    assert.equal(substrate.ENTRY_NAMES.includes(substrate.ENTRY), true);
  },
);

test(
  `${substrate.FLAVOR}: embedded artifact tests run green (M5a)`,
  () => {
    assert.deepEqual(substrate.runEmbeddedTests(), []);
  },
);

test(
  `${substrate.FLAVOR}: every frozen accept case re-parses to the native bound map (M5b)`,
  { skip: corpus && corpus.cases.length > 0 ? false : `no corpus cases at ${corpusPath}` },
  () => {
    assert.ok(corpus, "corpus must exist");
    const accepts = corpus.cases.filter((c) => c.kind === "accept");
    assert.ok(accepts.length > 0, "the corpus carries accept rows");
    for (const [index, row] of accepts.entries()) {
      let bound: Record<string, unknown>;
      try {
        bound = substrate.parseBound(row.input);
      } catch (err) {
        throw new Error(
          `accept #${index} rejected: ${row.input}\n${(err as Error).message}`,
        );
      }
      if (row.bound !== undefined) {
        assert.ok(
          same(bound, row.bound),
          `bound drift at #${index}: ${row.input}\nwant ${brief(row.bound)}\ngot  ${brief(bound)}`,
        );
      }
    }
  },
);

test(
  `${substrate.FLAVOR}: every frozen reject case rejects (M5b)`,
  { skip: corpus && corpus.cases.length > 0 ? false : `no corpus cases at ${corpusPath}` },
  () => {
    assert.ok(corpus, "corpus must exist");
    const rejects = corpus.cases.filter((c) => c.kind === "reject");
    for (const [index, row] of rejects.entries()) {
      let threw = false;
      try {
        substrate.parseBound(row.input);
      } catch {
        threw = true;
      }
      assert.ok(threw, `reject #${index} accepted: ${row.input}`);
    }
  },
);

            test(
              `${substrate.FLAVOR}: M3 — the executable renderer reproduces every frozen face byte-exact`,
              {
                skip:
                  corpus && corpus.cases.length > 0
                    ? false
                    : `no corpus cases at ${corpusPath}`,
              },
              () => {
                assert.ok(corpus, "corpus must exist");
                const rows = corpus.cases.filter(
                  (c) => (c as unknown as { rendered?: Record<string, string> }).rendered !== undefined,
                );
                assert.ok(rows.length > 0, "the corpus carries rendered rows");
                for (const [index, row] of rows.entries()) {
                  const bound = substrate.parseBound(row.input);
                  const rendered = (row as unknown as { rendered: Record<string, string> }).rendered;
                  for (const [face, expected] of Object.entries(rendered)) {
                    const actual = substrate.renderBound(bound, face);
                    assert.equal(
                      actual,
                      expected,
                      `render drift at #${index} (${face}): ${row.input}\nwant ${JSON.stringify(expected)}\ngot  ${JSON.stringify(actual)}`,
                    );
                  }
                }
              },
            );

            test(
              `${substrate.FLAVOR}: M4 — the executable deriver reproduces every frozen derive byte-exact`,
              {
                skip:
                  corpus && corpus.cases.length > 0
                    ? false
                    : `no corpus cases at ${corpusPath}`,
              },
              () => {
                assert.ok(corpus, "corpus must exist");
                const rows = corpus.cases.filter(
                  (c) => (c as unknown as { derived?: Record<string, string> }).derived !== undefined,
                );
                assert.ok(rows.length > 0, "the corpus carries derived rows");
                for (const [index, row] of rows.entries()) {
                  const bound = substrate.parseBound(row.input);
                  const derived = (row as unknown as { derived: Record<string, string> }).derived;
                  for (const [name, expected] of Object.entries(derived)) {
                    const actual = substrate.deriveBound(name, bound);
                    assert.equal(
                      actual,
                      expected,
                      `derive drift at #${index} (${name}): ${row.input}\nwant ${JSON.stringify(expected)}\ngot  ${JSON.stringify(actual)}`,
                    );
                  }
                }
              },
            );

            test(
  `${substrate.FLAVOR}: differential — the hand mirror agrees with the artifact on accept/reject`,
  {
    skip: impl
      ? false
      : "the hand mirror is corpus-mode (no grammar implementation): the substrate IS the parse lane",
  },
  () => {
    assert.ok(corpus, "corpus must exist");
    const mirror = impl!;
    for (const [index, row] of corpus.cases.entries()) {
      let mirrorOk = true;
      try {
        mirror.parse(row.input);
      } catch {
        mirrorOk = false;
      }
      let substrateOk = true;
      try {
        substrate.parseBound(row.input);
      } catch {
        substrateOk = false;
      }
      assert.equal(
        mirrorOk,
        substrateOk,
        `differential drift at #${index} (${row.kind}): ${row.input} — ` +
          `hand ${mirrorOk ? "accepts" : "rejects"}, artifact ${substrateOk ? "accepts" : "rejects"}`,
      );
    }
  },
);
