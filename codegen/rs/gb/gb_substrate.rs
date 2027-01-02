//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/gb.json (checksum
//! sha256:a5343fd5f0844dea2158de738d093af6b1a77df5b9fa057d17b8f4bb4fb99bf5, source_hash 1a24b1814cd2a90cd5226f45dc40e1d9741656a6b02ff20abadba03a98a41a72,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod gb_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "gb";
pub const GRAMMAR: &str = "PubidGb";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:a5343fd5f0844dea2158de738d093af6b1a77df5b9fa057d17b8f4bb4fb99bf5";
pub const SOURCE_HASH: &str = "1a24b1814cd2a90cd5226f45dc40e1d9741656a6b02ff20abadba03a98a41a72";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("publisher_code", "publisher_code", "string"),
    ("number", "number", "string"),
    ("part", "part", "string"),
    ("year", "year", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["publisher_code", "number", "part", "year"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["publisher_code", "number", "part", "year"];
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
    "rule industry_code: branches 1 and 17 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule industry_code: branches 2 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule industry_code: branches 5 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule industry_code: branches 6 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule industry_code: branches 15 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
