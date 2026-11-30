# frozen_string_literal: true

module Pubid
  module Grammar
    module Codegen
      # Emits the Rust substrate for one flavor:
      #
      #   <flavor>_substrate.rs         — the mechanical surface (M1 parse
      #                          lane through parsanol over the artifact,
      #                          M2 binding/wire tables, M3 face order, M4
      #                          URN template, M5a embedded-test runner)
      #   <flavor>_substrate_tests.rs   — the M5b corpus scaffold
      #                          (accept/reject/bound parity against
      #                          corpora/<flavor>/corpus.json)
      #
      # Wire-up (documented in the emitted header): drop both files into
      # pubid-rs `crates/pubid-core/src/` (the crate's flat-file module
      # convention) and declare
      # `pub mod <flavor>_substrate;` +
      # `#[cfg(test)] mod <flavor>_substrate_tests;` in lib.rs. Emission
      # is deterministic.
      class RsEmitter
        def initialize(artifact)
          @artifact = artifact
        end

        def emit
          {
            "#{artifact.flavor}_substrate.rs" => substrate_rs,
            "#{artifact.flavor}_substrate_tests.rs" => substrate_tests_rs,
          }
        end

        private

        attr_reader :artifact

        def s(value)
          JSON.generate(value.to_s)
        end

        def header(guard_line, wire_line = nil)
          lines = [
            "//! GENERATED FILE — do not edit. Emitted by pubid-grammar",
            "//! `scripts/codegen` (pubid/pubid-grammar#158) from",
            "//! artifacts/#{artifact.flavor}.json (checksum",
            "//! #{artifact.checksum}, source_hash #{artifact.source_hash},",
            "//! compiler_version #{artifact.compiler_version}).",
            "//!",
          ]
          lines << "//! #{wire_line}" if wire_line
          lines += [
            "//! #{guard_line}",
            "//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the",
            "//! hand flavor module imports this substrate and carries only",
            "//! the semantic delta (docs/CODEGEN-SPEC.md section 3).",
          ]
          lines.join("\n")
        end

        def bindings
          entry = artifact.main_entry
          entry ? entry.bindings : []
        end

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

        def render_faces
          if artifact.render_faces.any?
            render_face_fields
          else
            bindings.map(&:capture)
          end
        end

        # The declared-render/derive predicate: a flavor that declares
        # the surface gets the M3/M4 gates in its scaffold — every frozen
        # face and derive reproduces byte-exact through the engine's
        # declared-spec evaluator.
        def render_or_derive_declared?
          artifact.render_faces.any? || artifact.derive.any?
        end

        # The M3/M4 scaffold gates (declared flavors only). Empty for
        # flavors without the declarations — their scaffold keeps
        # today's shape; the declared form joins the template mid-line
        # after the reject test's closing brace.
        def m3_m4_scaffold_tests
          return "" unless render_or_derive_declared?

          "\n\n" + (<<~RS).chomp
            #[test]
            fn declared_render_and_derive_reproduce_the_frozen_rows() {
                let cases = match corpus_cases() {
                    Some(cases) if !cases.is_empty() => cases,
                    _ => return,
                };
                let some_artifact = artifact().expect("PARG_ARTIFACT_DIR (or the sibling checkout) must carry the artifact");
                let mut seen = 0usize;
                for (index, row) in cases.iter().enumerate() {
                    if row["kind"] == "reject" {
                        continue;
                    }
                    let input = row["input"].as_str().unwrap();
                    if let Some(rendered) = row.get("rendered").and_then(|r| r.as_object()) {
                        for (face, expected) in rendered {
                            let want = expected.as_str().unwrap();
                            let out = some_artifact
                                .render_string(substrate::ENTRY, input, face)
                                .unwrap_or_else(|e| panic!("render {index} ({face}) failed: {input}: {e}"));
                            assert!(
                                out == *want,
                                "render drift at {index} ({face}): {input}\\nwant {want}\\ngot  {out}",
                            );
                            seen += 1;
                        }
                    }
                    if let Some(derived) = row.get("derived").and_then(|r| r.as_object()) {
                        for (name, expected) in derived {
                            let want = expected.as_str().unwrap();
                            let out = some_artifact
                                .derive_string(substrate::ENTRY, input, name)
                                .unwrap_or_else(|e| panic!("derive {index} ({name}) failed: {input}: {e}"));
                            assert!(
                                out == *want,
                                "derive drift at {index} ({name}): {input}\\nwant {want}\\ngot  {out}",
                            );
                            seen += 1;
                        }
                    }
                }
                assert!(seen > 0, "the corpus carries rendered/derived rows");
            }
          RS
        end

        def substrate_rs
          <<~RS
            #{header("The parse lane runs the baked artifact through the\n//! parsanol engine — no grammar is re-transcribed here.",
                     "Wire-up: drop beside the flavor modules and declare\n//! `pub mod #{artifact.flavor}_substrate;` in crates/pubid-core/src/lib.rs.")}
            use parsanol::PargArtifact;
            use serde_json::Value;

            pub const FLAVOR: &str = #{s(artifact.flavor)};
            pub const GRAMMAR: &str = #{s(artifact.grammar)};
            pub const ENTRY: &str = #{s(artifact.default_entry)};
            pub const SHAPE: &str = #{s(artifact.shape)};
            pub const EDITION: u32 = #{artifact.edition};
            pub const ARTIFACT_CHECKSUM: &str = #{s(artifact.checksum)};
            pub const SOURCE_HASH: &str = #{s(artifact.source_hash)};
            pub const COMPILER_VERSION: &str = #{s(artifact.compiler_version)};

            /// The artifact's entries; ENTRY is the substrate's parse lane.
            pub const ENTRY_NAMES: &[&str] = &[#{artifact.entry_names.map { |n| s(n) }.join(", ")}];

            /// M2 — the declared binding table: (capture, path, type), in
            /// artifact declaration order. The preprocess hooks are named in
            /// the generated bindings table of the schema; the hook bodies
            /// stay registry-side (the wiring is mechanical, the function is
            /// not).
            pub const BINDINGS: &[(&str, &str, &str)] = &[
            #{bindings.map { |b| "    (#{s(b.capture)}, #{s(b.path)}, #{s(b.type)})," }.join("\n")}
            ];

            /// M2 — the wire keys (the declared paths), declaration order.
            pub const WIRE_KEYS: &[&str] = &[#{bindings.map { |b| s(b.path) }.join(", ")}];

            /// M3 — the render-face order. #{artifact.render_faces.any? ? "The flavor declares its F6 render spec; this is the declared field order." : "No render spec is declared; this is the capture declaration order and the joins stay hand-side."}
            pub const RENDER_FACES: &[&str] = &[#{render_faces.map { |f| s(f) }.join(", ")}];
            /// The declared render spec variants, executable through the engine.
            pub const RENDER_FACES_DECLARED: &[&str] = &[#{artifact.render_faces.map { |f| s(f) }.join(", ")}];
            /// M4 — the declared derive (URN) template, or None when the
            /// flavor declares none (composition stays hand-side).
            pub const URN_TEMPLATE: Option<&str> = #{artifact.derive["urn"] ? "Some(#{s(artifact.derive["urn"])})" : "None"};
            /// The declared derive spec names, executable through the engine.
            pub const DERIVE_DECLARED: &[&str] = &[#{artifact.derive.keys.sort.map { |d| s(d) }.join(", ")}];

            #{unless artifact.order_warnings.empty?
              "/// The artifact's ordered-choice advisories (lint), verbatim —\n/// ordering is semantic in an ordered-choice grammar.\npub const ORDER_WARNINGS: &[&str] = &[\n#{artifact.order_warnings.map { |w| "    #{s(w)}," }.join("\n")}\n];"
            end}

            /// M1+M2 — parse and bind through the artifact. `None` on reject.
            pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
                artifact.parse_and_bind(ENTRY, input).ok()
            }

            /// M5a — the artifact's embedded tests. Empty vector is green.
            pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
                artifact.run_tests()
            }
          RS
        end

        def substrate_tests_rs
          <<~RS
            #{header("The M5b conformance scaffold: the corpus gate (every frozen\n//! case re-parses to the native bound map), the embedded smoke.\n//! The artifact + corpus come from PARG_ARTIFACT_DIR /\n//! PARG_CORPORA_DIR (the pubid-grammar checkout) — the same\n//! convention as the grammar CI's Rust leg.",
                     "Wire-up: declare `#[cfg(test)] mod #{artifact.flavor}_substrate_tests;` beside\n//! `pub mod #{artifact.flavor}_substrate;` in crates/pubid-core/src/lib.rs.")}
            use std::path::{Path, PathBuf};

            use serde_json::Value;

            use crate::artifact::load_artifact;
            use crate::#{artifact.flavor}_substrate as substrate;

            /// Key-order-insensitive compare (the corpus-parity convention):
            /// Ruby's JSON.generate preserves insertion order, serde does
            /// not, so key order is not a drift signal.
            fn canon(node: &Value) -> Value {
                match node {
                    Value::Array(items) => {
                        Value::Array(items.iter().map(canon).collect())
                    }
                    Value::Object(map) => {
                        let mut keys: Vec<&String> = map.keys().collect();
                        keys.sort();
                        let mut out = serde_json::Map::new();
                        for key in keys {
                            out.insert(key.clone(), canon(&map[key]));
                        }
                        Value::Object(out)
                    }
                    other => other.clone(),
                }
            }

            fn same(a: &Value, b: &Value) -> bool {
                serde_json::to_string(&canon(a)).unwrap() == serde_json::to_string(&canon(b)).unwrap()
            }

            fn brief(value: &Value) -> String {
                let text = serde_json::to_string(&canon(value)).unwrap();
                text.chars().take(240).collect()
            }

            fn env_dir(name: &str, sibling: &str) -> Option<PathBuf> {
                std::env::var(name).ok().map(PathBuf::from).or_else(|| {
                    let dir = Path::new(sibling).to_path_buf();
                    dir.is_dir().then_some(dir)
                })
            }

            fn corpus_path() -> Option<PathBuf> {
                let corpora = env_dir("PARG_CORPORA_DIR", "../pubid-grammar/corpora")?;
                let path = corpora.join(substrate::FLAVOR).join("corpus.json");
                path.is_file().then_some(path)
            }

            /// The frozen corpus cases, or None when the corpus is
            /// absent (or carries no rows — nothing is frozen there).
            fn corpus_cases() -> Option<Vec<Value>> {
                let path = corpus_path()?;
                let corpus: Value =
                    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
                corpus["cases"].as_array().cloned()
            }

            fn artifact() -> Option<parsanol::PargArtifact> {
                let dir = env_dir("PARG_ARTIFACT_DIR", "../pubid-grammar/artifacts")?;
                load_artifact(dir.join(format!("{}.json", substrate::FLAVOR))).ok()
            }
            #[test]
            fn freshness_envelope() {
                assert!(!substrate::ARTIFACT_CHECKSUM.is_empty());
                assert!(!substrate::SOURCE_HASH.is_empty(), "source_hash must be present");
                assert!(!substrate::COMPILER_VERSION.is_empty(), "compiler_version must be present");
                assert!(substrate::ENTRY_NAMES.contains(&substrate::ENTRY));
            }

            #[test]
            fn embedded_tests_green() {
                let some_artifact = artifact().expect("PARG_ARTIFACT_DIR (or the sibling checkout) must carry the artifact");
                assert!(
                    substrate::run_embedded_tests(&some_artifact).is_empty(),
                    "embedded tests must run green"
                );
            }

            #[test]
            fn accept_rows_reproduce_the_native_bound_map() {
                let cases = match corpus_cases() {
                    Some(cases) if !cases.is_empty() => cases,
                    // An empty (or absent) corpus freezes nothing: the
                    // gate has no rows to hold, so it skips.
                    _ => return,
                };
                let some_artifact = artifact().expect("PARG_ARTIFACT_DIR (or the sibling checkout) must carry the artifact");
                let mut seen = 0usize;
                for (index, row) in cases.iter().enumerate() {
                    if row["kind"] != "accept" {
                        continue;
                    }
                    let input = row["input"].as_str().unwrap();
                    let bound = substrate::parse_bound(&some_artifact, input)
                        .unwrap_or_else(|| panic!("accept {index} rejected: {input}"));
                    if row.get("bound").is_some() {
                        let want = &row["bound"];
                        assert!(
                            same(&bound, want),
                            "bound drift at {index}: {input}\\nwant {}\\ngot  {}",
                            brief(want),
                            brief(&bound),
                        );
                    }
                    seen += 1;
                }
                assert!(seen > 0, "the corpus carries accept rows");
            }

            #[test]
            fn reject_rows_reject() {
                let cases = match corpus_cases() {
                    Some(cases) if !cases.is_empty() => cases,
                    _ => return,
                };
                let some_artifact = artifact().expect("PARG_ARTIFACT_DIR (or the sibling checkout) must carry the artifact");
                for (index, row) in cases.iter().enumerate() {
                    if row["kind"] != "reject" {
                        continue;
                    }
                    let input = row["input"].as_str().unwrap();
                    assert!(
                        substrate::parse_bound(&some_artifact, input).is_none(),
                        "reject {index} accepted: {input}"
                    );
                }
            }#{m3_m4_scaffold_tests}
          RS
        end
      end
    end
  end
end
