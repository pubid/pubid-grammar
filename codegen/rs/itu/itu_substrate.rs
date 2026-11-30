//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/itu.json (checksum
//! sha256:4f7aade653aaf683a241b15bb51812cff3517e55b90436446e42c88ff7bf4748, source_hash cfea5bc964d9f577ca5904520085a0d4fabbe2ad571abf049c6848511a78e695,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod itu_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "itu";
pub const GRAMMAR: &str = "PubidItu";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:4f7aade653aaf683a241b15bb51812cff3517e55b90436446e42c88ff7bf4748";
pub const SOURCE_HASH: &str = "cfea5bc964d9f577ca5904520085a0d4fabbe2ad571abf049c6848511a78e695";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("sector", "sector", "string"),
    ("series", "series", "string"),
    ("series_word", "series_word", "string"),
    ("number", "number", "string"),
    ("subseries", "subseries", "string"),
    ("series_suffix", "series_suffix", "string"),
    ("series_suffix_spaced", "series_suffix_spaced", "string"),
    ("qualifier", "qualifier", "string"),
    ("qualifier_spaced", "qualifier_spaced", "string"),
    ("year", "year", "string"),
    ("month", "month", "string"),
    ("day", "day", "string"),
    ("roman_month", "roman_month", "string"),
    ("language", "language", "string"),
    ("attachment", "attachment", "string"),
    ("range_end", "range_end", "string"),
    ("part", "parts[].part", "string"),
    ("imp_marker", "imp_marker", "string"),
    ("version", "version", "string"),
    ("series_dash", "series_dash", "string"),
    ("combined", "combined", "raw"),
    ("technical", "technical", "string"),
    ("supplement_type", "supplement_type", "string"),
    ("supplement_space", "supplement_space", "string"),
    ("supplement_number", "supplement_number", "string"),
    ("supplement_month", "supplement_month", "string"),
    ("supplement_year", "supplement_year", "string"),
    ("base", "base", "raw"),
    ("annex_number", "annex_number", "string"),
    ("appendix_number", "appendix_number", "string"),
    ("appendix_material", "appendix_material", "string"),
    ("supplement_slash", "supplement_slash", "string"),
    ("report_marker", "report_marker", "string"),
    ("resolution_marker", "resolution_marker", "string"),
    ("_op_bull", "_op_bull", "string"),
    ("contribution_marker", "contribution_marker", "string"),
    ("handbook_marker", "handbook_marker", "string"),
    ("study_group", "study_group", "string"),
    ("has_bl", "has_bl", "string"),
    ("bracketed", "bracketed", "string"),
    ("question_colon", "question_colon", "string"),
    ("common_text_twin", "common_text_twin", "string"),
    ("annex_to", "annex_to", "raw"),
    ("radio_regulations", "radio_regulations", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["sector", "series", "series_word", "number", "subseries", "series_suffix", "series_suffix_spaced", "qualifier", "qualifier_spaced", "year", "month", "day", "roman_month", "language", "attachment", "range_end", "parts[].part", "imp_marker", "version", "series_dash", "combined", "technical", "supplement_type", "supplement_space", "supplement_number", "supplement_month", "supplement_year", "base", "annex_number", "appendix_number", "appendix_material", "supplement_slash", "report_marker", "resolution_marker", "_op_bull", "contribution_marker", "handbook_marker", "study_group", "has_bl", "bracketed", "question_colon", "common_text_twin", "annex_to", "radio_regulations"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["sector", "series", "series_word", "number", "subseries", "series_suffix", "series_suffix_spaced", "qualifier", "qualifier_spaced", "year", "month", "day", "roman_month", "language", "attachment", "range_end", "part", "imp_marker", "version", "series_dash", "combined", "technical", "supplement_type", "supplement_space", "supplement_number", "supplement_month", "supplement_year", "base", "annex_number", "appendix_number", "appendix_material", "supplement_slash", "report_marker", "resolution_marker", "_op_bull", "contribution_marker", "handbook_marker", "study_group", "has_bl", "bracketed", "question_colon", "common_text_twin", "annex_to", "radio_regulations"];
/// The declared render spec variants, executable through the engine.
pub const RENDER_FACES_DECLARED: &[&str] = &[];
/// M4 — the declared derive (URN) template, or None when the
/// flavor declares none (composition stays hand-side).
pub const URN_TEMPLATE: Option<&str> = None;
/// The declared derive spec names, executable through the engine.
pub const DERIVE_DECLARED: &[&str] = &[];

/// The artifact's ordered-choice advisories (lint), verbatim —
/// ordering is semantic in an ordered-choice grammar.
pub const ORDER_WARNINGS: &[&str] = &[
    "rule non_pipe: branches 1 and 2 are order-dependent (first set not statically known)",
    "rule series_suffix_word: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule base_report: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule base_resolution: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule base: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule base: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule base: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule base: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule base: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule base: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement_identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement_identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement_identifier: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement_identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement_identifier: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement_identifier: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 3 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 3 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 3 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 3 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 4 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 5 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 8 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 8 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 8 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 9 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 9 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_month: branches 10 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule ob_date: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule special_publication: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 2 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 3 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 3 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 3 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 3 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 3 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 3 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 3 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 3 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 3 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 3 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 3 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 3 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 4 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 4 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 4 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 4 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 4 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 4 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 4 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 4 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 4 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 4 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 5 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 5 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 5 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 5 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 5 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 5 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 5 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 5 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 5 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 5 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 6 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 6 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 6 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 6 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 6 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 6 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 6 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 6 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 6 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 7 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 7 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 7 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 7 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 7 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 7 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 7 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 7 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 7 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 8 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 8 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 8 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 8 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 8 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 8 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 8 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 8 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 9 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 9 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 9 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 9 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 9 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 9 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 9 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 10 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 10 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 10 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 10 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 10 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 10 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 11 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 11 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 11 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 11 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 11 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 12 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 12 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 12 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 12 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 13 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 13 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 13 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 14 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 14 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule itu_identifier: branches 15 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
