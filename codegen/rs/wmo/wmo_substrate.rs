//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/wmo.json (checksum
//! sha256:f45e21fd4eb6b2bed6d5752c1f1e1ebc5036e67d58d7f8fcf1b6b2171a266fef, source_hash 19e2416ed1c54b42eda1377b7624c1fe76f7d3093665060dec831c591b04c10d,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod wmo_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "wmo";
pub const GRAMMAR: &str = "PubidWmo";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:f45e21fd4eb6b2bed6d5752c1f1e1ebc5036e67d58d7f8fcf1b6b2171a266fef";
pub const SOURCE_HASH: &str = "19e2416ed1c54b42eda1377b7624c1fe76f7d3093665060dec831c591b04c10d";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("series_head", "series_head", "string"),
    ("doc_number", "doc_number", "string"),
    ("edition_value", "edition_value", "string"),
    ("volume", "volume", "string"),
    ("edition_status", "edition_status", "string"),
    ("updated_in", "updated_in", "string"),
    ("annex_marker", "annex_marker", "string"),
    ("annex_letter", "annex_letter", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["series_head", "doc_number", "edition_value", "volume", "edition_status", "updated_in", "annex_marker", "annex_letter"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["series_head", "doc_number", "edition_value", "volume", "edition_status", "updated_in", "annex_marker", "annex_letter"];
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
    "rule series_head: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 1 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 2 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 3 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 4 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 4 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 5 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 5 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 6 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule volume_roman: branches 7 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
