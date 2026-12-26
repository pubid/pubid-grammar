//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/aia.json (checksum
//! sha256:36c950caff19f9ade091217a9b56a6f951bfe9597d5b6fa7d73f25559130c1f9, source_hash 705e6d9d15263dd73d4d65b61daf2bda7b2666a9f266f691c793b937b790cf71,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod aia_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "aia";
pub const GRAMMAR: &str = "PubidAia";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:36c950caff19f9ade091217a9b56a6f951bfe9597d5b6fa7d73f25559130c1f9";
pub const SOURCE_HASH: &str = "705e6d9d15263dd73d4d65b61daf2bda7b2666a9f266f691c793b937b790cf71";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("series", "series", "string"),
    ("series_separator", "series_separator", "string"),
    ("number", "number", "string"),
    ("dash_number", "dash_number", "string"),
    ("style", "style", "string"),
    ("range_end", "range_end", "string"),
    ("revision_marker", "revision_marker", "string"),
    ("revision", "revision", "string"),
    ("copublisher", "copublisher", "string"),
    ("report_series", "report_series", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["series", "series_separator", "number", "dash_number", "style", "range_end", "revision_marker", "revision", "copublisher", "report_series"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["series", "series_separator", "number", "dash_number", "style", "range_end", "revision_marker", "revision", "copublisher", "report_series"];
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
    "rule identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
