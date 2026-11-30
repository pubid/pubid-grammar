# frozen_string_literal: true

module Pubid
  module Grammar
    module Codegen
      # Emits the TypeScript substrate for one flavor:
      #
      #   substrate.ts    — the mechanical surface (M1 parse lane through
      #                     the parsanol runtime over the baked artifact,
      #                     M2 binding/wire tables, M3 render-face table +
      #                     declared-spec renderer, M4 URN template,
      #                     M5a embedded-test runner)
      #   parity.test.ts  — the M5b corpus scaffold (accept/reject/bound
      #                     parity against corpora/<flavor>/corpus.json)
      #                     plus the differential gate against the hand
      #                     mirror's accept/reject behavior.
      #
      # The import surface is the pubid-ts package layout
      # (src/parg/runtime.js, src/flavors/index.js): the consumer vendors
      # the emitted files unchanged. Emission is deterministic — the same
      # artifact emits byte-identical text.
      class TsEmitter
        def initialize(artifact)
          @artifact = artifact
        end

        def emit
          {
            "substrate.ts" => substrate_ts,
            "parity.test.ts" => parity_test_ts,
          }
        end

        private

        attr_reader :artifact

        def s(value)
          JSON.generate(value.to_s)
        end

        def header(guard_line)
          lines = [
            "//! GENERATED FILE — do not edit. Emitted by pubid-grammar",
            "//! `scripts/codegen` (pubid/pubid-grammar#158) from",
            "//! artifacts/#{artifact.flavor}.json (checksum",
            "//! #{artifact.checksum}, source_hash #{artifact.source_hash},",
            "//! compiler_version #{artifact.compiler_version}).",
            "//!",
            "//! #{guard_line}",
            "//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the",
            "//! hand flavor module imports this substrate and carries only",
            "//! the semantic delta (docs/CODEGEN-SPEC.md section 3).",
          ]
          lines.join("\n")
        end

        # The declared render face's field order (M3): a walk of the
        # cond/field/literal spec, first occurrence wins.
        def render_face_fields(face = "default")
          spec = artifact.render_spec(face)
          return [] unless spec.is_a?(Array)

          fields = []
          walk = ->(segments) do
            segments.each do |seg|
              case seg["type"]
              when "field"
                name = seg["field"]
                fields << name unless fields.include?(name)
              when "cond"
                walk.call(seg["then"])
              end
            end
          end
          walk.call(spec)
          fields
        end

        # The binding rows of the substrate's entry, in declaration order.
        def bindings
          entry = artifact.main_entry
          entry ? entry.bindings : []
        end

        # The render-face order (M3). When the flavor declares its F6
        # render spec, the declared field order IS the face order; the
        # capture declaration order stands in otherwise.
        def render_faces
          if artifact.render_faces.any?
            render_face_fields
          else
            bindings.map(&:capture)
          end
        end

        # The declared-render/derive predicates: a flavor that declares
        # the surface carries the EXECUTABLE form in its substrate (the
        # spec tree + the local evaluator), so the renderer/deriver works
        # in every environment the substrate drops into — the wasm
        # runtime, the worker's pure-TS engine, the model layer — with no
        # render service on the runtime at all. Flavors without the
        # declaration keep the service-delegating surface (the joins are
        # semantic, hand-side).
        def render_declared?
          artifact.render_faces.any?
        end

        def derive_declared?
          artifact.derive.any?
        end

        # The import-free invariant: the engine registers into the
        # substrate (`registerRuntime`) instead of the substrate importing
        # it, so one emission serves both canonical drop-ins verbatim —
        # `src/flavors/<flavor>/generated/` (vendored into the consumer)
        # and `test/generated/<flavor>/` (the harness), both three levels
        # below the pubid-ts package root. Neither drop-in edits the file.
        RUNTIME_IMPORT = "../../../src/parg/runtime.js"
        FLAVORS_IMPORT = "../../../src/flavors/index.js"

        def substrate_ts
          <<~TS
            #{header("The parse lane runs the baked artifact through the\n//! registered parsanol runtime — no grammar is re-transcribed here\n//! and the substrate carries no consumer import.")}

            export const FLAVOR = #{s(artifact.flavor)};
            export const GRAMMAR = #{s(artifact.grammar)};
            export const ENTRY = #{s(artifact.default_entry)};
            export const SHAPE = #{s(artifact.shape)};
            export const EDITION = #{artifact.edition};
            export const ARTIFACT_CHECKSUM = #{s(artifact.checksum)};
            export const SOURCE_HASH = #{s(artifact.source_hash)};
            export const COMPILER_VERSION = #{s(artifact.compiler_version)};

            /** The artifact's entries; ENTRY is the substrate's parse lane. */
            export const ENTRY_NAMES = #{JSON.generate(artifact.entry_names)} as const;

            /** One declared binding row (capture → wire path), artifact order. */
            export interface BindingRow {
              capture: string;
              path: string;
              type: string;
              card: string | null;
              preprocess: string | null;
            }

            /** M2 — the declared binding table, in artifact declaration order. */
            export const BINDINGS: readonly BindingRow[] = #{JSON.generate(bindings.map { |b| { capture: b.capture, path: b.path, type: b.type, card: b.card, preprocess: b.preprocess } })};

            /** M2 — the wire keys (the declared paths), declaration order. */
            export const WIRE_KEYS = #{JSON.generate(bindings.map(&:path))} as const;

            /** M3 — the render-face order. #{artifact.render_faces.any? ? "The flavor declares its F6 render spec; this is the declared field order." : "No render spec is declared; this is the capture declaration order and the joins stay hand-side."} */
            export const RENDER_FACES = #{JSON.generate(render_faces)} as const;
            /** The declared render spec variants, executable via renderBound(). */
            export const RENDER_FACES_DECLARED = #{JSON.generate(artifact.render_faces)} as const;
            /** M4 — the declared derive (URN) template, or null when the
             * flavor declares none (composition stays hand-side). */
            export const URN_TEMPLATE: string | null = #{artifact.derive["urn"] ? s(artifact.derive["urn"]) : "null"};
            /** The declared derive spec names, executable via deriveBound(). */
            export const DERIVE_DECLARED = #{JSON.generate(artifact.derive.keys.sort)} as const;

            #{unless artifact.order_warnings.empty?
              "/** The artifact's ordered-choice advisories (lint), verbatim —\n * ordering is semantic in an ordered-choice grammar. */\nexport const ORDER_WARNINGS = #{JSON.generate(artifact.order_warnings)} as const;"
            end}

            /** The engine surface the substrate drives (structurally the
             * parsanol runtime; declared here so the substrate carries no
             * consumer import and drops into any location unchanged).
             * parseAndBind is the contract; the rest are the engine's
             * declared-artifact services, optional so an alternate engine
             * (the worker's pure-TS lane) can carry parse only. */
            export interface SubstrateRuntime {
              parseAndBind(input: string): Record<string, unknown> | null | undefined;
              materialize?(input: string): { entry: string; attributes: Record<string, unknown> } | null | undefined;
              render?(bound: Record<string, unknown>, variant?: string): string;
              derive?(name: string, bound: Record<string, unknown>): string;
              runTests?(): string[];
            }

            let loadRuntime: (() => SubstrateRuntime) | undefined;
            let once: SubstrateRuntime | undefined;
            /** The vendor registers its engine once at module init:
             * `registerRuntime(() => PubidRuntime.load(FLAVOR, ENTRY))`. */
            export function registerRuntime(load: () => SubstrateRuntime): void {
              loadRuntime = load;
            }
            /** The checksum-verified runtime over this flavor's artifact. */
            export function runtime(): SubstrateRuntime {
              if (loadRuntime === undefined) {
                throw new Error(`${FLAVOR}: substrate runtime not registered — call registerRuntime() at module init`);
              }
              return (once ??= loadRuntime());
            }

            /** M1+M2 — parse and bind through the artifact. Rejects throw. */
            export function parseBound(input: string): Record<string, unknown> {
              const bound = runtime().parseAndBind(input);
              if (bound === null || bound === undefined) {
                throw new Error(`${FLAVOR}: cannot parse ${JSON.stringify(input)}`);
              }
              return bound;
            }

            /** M2 — the mechanical bound→wire flatten: every capture node
             * ({value, offset, …}) resolves to its value, raw wrappers
             * recurse, arrays map. The declared scalar paths arrive
             * already resolved by the bindings; this normalizes the raw
             * wrappers the model layer reads. */
            export function boundToWire(node: unknown): unknown {
              if (Array.isArray(node)) return node.map(boundToWire);
              if (node !== null && typeof node === "object") {
                const record = node as Record<string, unknown>;
                if ("offset" in record && typeof record["value"] === "string") {
                  return record["value"];
                }
                const out: Record<string, unknown> = {};
                for (const [key, value] of Object.entries(record)) {
                  out[key] = boundToWire(value);
                }
                return out;
              }
              return node;
            }

            /** The schema-driven static view (the artifact's schema, not
             * hand-written model code). Null on reject or when the
             * registered engine carries parse only. */
            export function materialize(input: string) {
              return runtime().materialize?.(input) ?? null;
            }

            #{if render_declared?
              (<<~TS).chomp
                /** M3 — the declared F6 render spec, verbatim. The
                 * declaration IS the renderer (docs/CODEGEN-SPEC.md M3):
                 * renderBound() evaluates it locally, no render service
                 * on the runtime needed. */
                export interface RenderSegment {
                  type: "field" | "literal" | "cond";
                  field?: string;
                  text?: string;
                  then?: RenderSegment[];
                }
                export const RENDER_SPECS: Readonly<Record<string, readonly RenderSegment[]>> = #{JSON.generate(artifact.data["render"])};

                /** The F6 segment walk: field / literal / cond-presence. */
                function renderSpecSegments(segments: readonly RenderSegment[], bound: Record<string, unknown>): string {
                  let out = "";
                  for (const segment of segments) {
                    if (segment.type === "field") {
                      const value = bound[segment.field as string];
                      out += value === undefined || value === null ? "" : String(value);
                    } else if (segment.type === "literal") {
                      out += segment.text ?? "";
                    } else if (segment.type === "cond") {
                      const value = bound[segment.field as string];
                      if (value !== undefined && value !== null) {
                        out += renderSpecSegments(segment.then ?? [], bound);
                      }
                    }
                  }
                  return out;
                }

                /** M3 — the executable renderer over the declared spec.
                 * Undefined for an undeclared variant. */
                export function renderBound(bound: Record<string, unknown>, variant = "default"): string | undefined {
                  const segments = RENDER_SPECS[variant];
                  return segments === undefined ? undefined : renderSpecSegments(segments, bound);
                }
              TS
            else
              (<<~TS).chomp
                /** M3 — the declared renderer (F6). Undefined when the flavor
                 * declares no render spec: the joins are semantic, hand-side. */
                export function renderBound(bound: Record<string, unknown>): string | undefined {
                  if (RENDER_FACES_DECLARED.length === 0) return undefined;
                  return runtime().render?.(bound);
                }
              TS
            end}

            #{if derive_declared?
              (<<~TS).chomp
                /** M4 — the declared derive templates (the URN template
                 * among them), evaluated locally: {field} interpolates
                 * from the bound map, absent fields render empty. */
                export const DERIVE_TEMPLATES: Readonly<Record<string, string>> = #{JSON.generate(artifact.derive)};

                /** M4 — the executable deriver over the declared
                 * templates. Undefined for an undeclared name. */
                export function deriveBound(name: string, bound: Record<string, unknown>): string | undefined {
                  const template = DERIVE_TEMPLATES[name];
                  if (template === undefined) return undefined;
                  return template.replace(/\\{(\\w+)\\}/g, (_match: string, field: string) => {
                    const value = bound[field];
                    return value === undefined || value === null ? "" : String(value);
                  });
                }
              TS
            else
              (<<~TS).chomp
                /** M4 — the declared derive evaluator (the URN template among
                 * them). Undefined when the flavor declares none. */
                export function deriveBound(name: string, bound: Record<string, unknown>): string | undefined {
                  if (!(DERIVE_DECLARED as readonly string[]).includes(name)) return undefined;
                  return runtime().derive?.(name, bound);
                }
              TS
            end}

            /** M5a — the artifact's embedded tests. Empty list is green. */
            export function runEmbeddedTests(): string[] {
              return runtime().runTests?.() ?? [];
            }
          TS
        end

        # The M3/M4 scaffold gates (declared flavors only): every frozen
        # render face and derive reproduces byte-exact through the
        # substrate's executable renderer/deriver. Empty for flavors
        # without the declarations — their scaffold keeps today's shape.
        # The text joins the template mid-line: empty keeps the emitted
        # bytes identical, the declared form ends at the scaffold's own
        # indent so `test(` continues the line.
        def m3_m4_scaffold_tests
          return "" unless render_declared? || derive_declared?

          indented = (<<~TS).chomp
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
                      `render drift at #${index} (${face}): ${row.input}\\nwant ${JSON.stringify(expected)}\\ngot  ${JSON.stringify(actual)}`,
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
                      `derive drift at #${index} (${name}): ${row.input}\\nwant ${JSON.stringify(expected)}\\ngot  ${JSON.stringify(actual)}`,
                    );
                  }
                }
              },
            );
          TS
          indented.split("\n").map { |line| line.empty? ? line : "            #{line}" }
                  .join("\n").concat("\n\n            ")
        end

        def parity_test_ts
          corpus_guard = artifact.corpus_path && File.file?(artifact.corpus_path.to_s)
          <<~TS
            #{header("The M5b conformance scaffold: the corpus gate (every frozen\n//! case re-parses to the native tree + bound map), the embedded\n//! smoke, and the differential gate against the hand mirror.")}
            import { existsSync, readFileSync } from "node:fs";
            import { join } from "node:path";
            import { test } from "node:test";
            import assert from "node:assert/strict";
            import * as substrate from "./substrate.js";
            import { PubidRuntime } from "#{RUNTIME_IMPORT}";
            import { grammarImplementation } from "#{FLAVORS_IMPORT}";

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
                      `accept #${index} rejected: ${row.input}\\n${(err as Error).message}`,
                    );
                  }
                  if (row.bound !== undefined) {
                    assert.ok(
                      same(bound, row.bound),
                      `bound drift at #${index}: ${row.input}\\nwant ${brief(row.bound)}\\ngot  ${brief(bound)}`,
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

            #{m3_m4_scaffold_tests}test(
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
          TS
        end
      end
    end
  end
end
