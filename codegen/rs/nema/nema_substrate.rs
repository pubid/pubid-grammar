//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/nema.json (checksum
//! sha256:964044c9820f3590cda5ba82dc3a22c5412675a66bf6c5f1c51e41ea029ed3a0, source_hash 720bfeb696cfd77bd4d863bbd457c18fe722f48adeb02d39b759b2a0d67a8dd8,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod nema_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "nema";
pub const GRAMMAR: &str = "PubidNema";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:964044c9820f3590cda5ba82dc3a22c5412675a66bf6c5f1c51e41ea029ed3a0";
pub const SOURCE_HASH: &str = "720bfeb696cfd77bd4d863bbd457c18fe722f48adeb02d39b759b2a0d67a8dd8";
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
    ("copublisher", "copublishers[].copublisher", "string"),
    ("series", "series", "string"),
    ("series_separator", "series_separator", "string"),
    ("number", "number", "string"),
    ("date_separator", "date_separator", "string"),
    ("year", "year", "string"),
    ("standard_keyword", "standard_keyword", "string"),
    ("affirmation_kind", "affirmation_kind", "string"),
    ("affirmation_year", "affirmation_year", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["publisher", "copublishers[].copublisher", "series", "series_separator", "number", "date_separator", "year", "standard_keyword", "affirmation_kind", "affirmation_year"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["publisher", "copublisher", "series", "series_separator", "number", "date_separator", "year", "standard_keyword", "affirmation_kind", "affirmation_year"];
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
    "rule publisher_group: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule publisher_group: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule publisher_group: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
