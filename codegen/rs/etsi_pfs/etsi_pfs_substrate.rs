//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/etsi_pfs.json (checksum
//! sha256:40e146a3eaf0e9c9bbc8d4e5677d73a7af1ff7c556f27cb36c424d6d0e088260, source_hash ef8d4dc37c0dffda62b5a00ea31ed3739eb73add4d427261e49fea7adb6a538e,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod etsi_pfs_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "etsi_pfs";
pub const GRAMMAR: &str = "PubidEtsiPfs";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:40e146a3eaf0e9c9bbc8d4e5677d73a7af1ff7c556f27cb36c424d6d0e088260";
pub const SOURCE_HASH: &str = "ef8d4dc37c0dffda62b5a00ea31ed3739eb73add4d427261e49fea7adb6a538e";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("type", "type", "string"),
    ("number", "number", "string"),
    ("minor", "minor", "string"),
    ("part", "part", "string"),
    ("part", "parts[].part", "string"),
    ("version", "version", "string"),
    ("edition", "edition", "string"),
    ("year", "year", "string"),
    ("month", "month", "string"),
    ("supplement", "supplements[].supplement", "raw"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["type", "number", "minor", "part", "parts[].part", "version", "edition", "year", "month", "supplements[].supplement"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["type", "number", "minor", "part", "part", "version", "edition", "year", "month", "supplement"];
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
