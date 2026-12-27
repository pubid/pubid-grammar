//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/aami.json (checksum
//! sha256:fe7c798c59d9b553f1b86e8c86d503711fb510b916d0a75af3d83e0c8d668473, source_hash 036cd44285f942863ae033050dde7b06046906efdc05348a5b2b79bb451c6d3a,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod aami_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "aami";
pub const GRAMMAR: &str = "PubidAami";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:fe7c798c59d9b553f1b86e8c86d503711fb510b916d0a75af3d83e0c8d668473";
pub const SOURCE_HASH: &str = "036cd44285f942863ae033050dde7b06046906efdc05348a5b2b79bb451c6d3a";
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
    ("accreditor", "accreditors[].accreditor", "string"),
    ("series", "series", "string"),
    ("number", "number", "string"),
    ("ps_marker", "ps_marker", "string"),
    ("year", "year", "string"),
    ("reaffirmation", "reaffirmation", "string"),
    ("amendment_separator", "amendments[].amendment_separator", "string"),
    ("amendment_kind", "amendments[].amendment_kind", "string"),
    ("amendment_number", "amendments[].amendment_number", "string"),
    ("amendment_year", "amendments[].amendment_year", "string"),
    ("amendment_reaffirmation", "amendments[].amendment_reaffirmation", "string"),
    ("variant", "variant", "string"),
    ("adoption", "adoption", "string"),
    ("corrigendum", "corrigendum", "string"),
    ("amendments_note", "amendments_note", "string"),
    ("historical", "historical", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["publisher", "copublishers[].copublisher", "accreditors[].accreditor", "series", "number", "ps_marker", "year", "reaffirmation", "amendments[].amendment_separator", "amendments[].amendment_kind", "amendments[].amendment_number", "amendments[].amendment_year", "amendments[].amendment_reaffirmation", "variant", "adoption", "corrigendum", "amendments_note", "historical"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["publisher", "copublisher", "accreditor", "series", "number", "ps_marker", "year", "reaffirmation", "amendment_separator", "amendment_kind", "amendment_number", "amendment_year", "amendment_reaffirmation", "variant", "adoption", "corrigendum", "amendments_note", "historical"];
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
    "rule reaffirmation: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 1 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 1 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 1 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 2 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 2 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 2 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 3 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 3 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 3 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 4 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 5 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmation: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule variant_word: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule variant_word: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
