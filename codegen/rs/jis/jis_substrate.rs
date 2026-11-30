//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/jis.json (checksum
//! sha256:b97ee1a6c24f21d44d3ec298b0a5b627ce4f8f3f9cf1fc26b8e7f240001da446, source_hash 1983ff0aabd2b969cf75a7b97426d89bce448ab890109299e6d4539b938c6075,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod jis_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "jis";
pub const GRAMMAR: &str = "PubidJis";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:b97ee1a6c24f21d44d3ec298b0a5b627ce4f8f3f9cf1fc26b8e7f240001da446";
pub const SOURCE_HASH: &str = "1983ff0aabd2b969cf75a7b97426d89bce448ab890109299e6d4539b938c6075";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("wes", "wes", "string"),
    ("wes_type", "wes_type", "string"),
    ("wes_language", "wes_language", "string"),
    ("type", "type", "string"),
    ("series", "series", "string"),
    ("number", "number", "string"),
    ("part", "parts[].part", "string"),
    ("year", "year", "string"),
    ("reaffirmed", "reaffirmed", "string"),
    ("language", "language", "string"),
    ("all_parts", "all_parts", "string"),
    ("amd_type", "amd_type", "string"),
    ("amd_number", "amd_number", "string"),
    ("amd_year", "amd_year", "string"),
    ("amd_reaffirmed", "amd_reaffirmed", "string"),
    ("expl_type", "expl_type", "string"),
    ("expl_number", "expl_number", "string"),
    ("corr_type", "corr_type", "string"),
    ("corr_number", "corr_number", "string"),
    ("corr_year", "corr_year", "string"),
    ("corr_reaffirmed", "corr_reaffirmed", "string"),
    ("symbol_present", "symbol_present", "string"),
    ("symbol_value", "symbol_value", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["wes", "wes_type", "wes_language", "type", "series", "number", "parts[].part", "year", "reaffirmed", "language", "all_parts", "amd_type", "amd_number", "amd_year", "amd_reaffirmed", "expl_type", "expl_number", "corr_type", "corr_number", "corr_year", "corr_reaffirmed", "symbol_present", "symbol_value"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["wes", "wes_type", "wes_language", "type", "series", "number", "part", "year", "reaffirmed", "language", "all_parts", "amd_type", "amd_number", "amd_year", "amd_reaffirmed", "expl_type", "expl_number", "corr_type", "corr_number", "corr_year", "corr_reaffirmed", "symbol_present", "symbol_value"];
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
    "rule supplement: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule symbol_value_char: branches 1 and 2 are order-dependent (first set not statically known)",
    "rule identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
