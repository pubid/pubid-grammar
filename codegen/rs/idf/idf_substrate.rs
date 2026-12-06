//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/idf.json (checksum
//! sha256:b199d305cfab63eeda8a84d9091cf6419f4875d5c07c77c48ccf8621050a7ff1, source_hash 545b5771d00909b31ec50c31cd78497ac1039d8e289265d141451e667f1128cc,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod idf_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "idf";
pub const GRAMMAR: &str = "PubidIdf";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:b199d305cfab63eeda8a84d9091cf6419f4875d5c07c77c48ccf8621050a7ff1";
pub const SOURCE_HASH: &str = "545b5771d00909b31ec50c31cd78497ac1039d8e289265d141451e667f1128cc";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("publisher", "publisher", "string"),
    ("number_with_part", "number_with_part", "string"),
    ("base_number_with_part", "base_number_with_part", "string"),
    ("date", "date", "string"),
    ("base_date", "base_date", "string"),
    ("stage_iteration", "stage_iteration", "string"),
    ("base_stage_iteration", "base_stage_iteration", "string"),
    ("type_with_stage", "type_with_stage", "string"),
    ("base_type_with_stage", "base_type_with_stage", "string"),
    ("all_parts", "all_parts", "string"),
    ("languages", "languages", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["publisher", "number_with_part", "base_number_with_part", "date", "base_date", "stage_iteration", "base_stage_iteration", "type_with_stage", "base_type_with_stage", "all_parts", "languages"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["publisher", "number_with_part", "base_number_with_part", "date", "base_date", "stage_iteration", "base_stage_iteration", "type_with_stage", "base_type_with_stage", "all_parts", "languages"];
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
    "rule dash: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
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
