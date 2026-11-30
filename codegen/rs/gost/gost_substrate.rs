//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/gost.json (checksum
//! sha256:7dad671f4b17ba0cdfcb652795c5128d1b6cedae69f20eb7a6949948f588e23b, source_hash d067829f030f27bd387b4c40859702a42c66f236bef5db7b276162982175c3f4,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod gost_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "gost";
pub const GRAMMAR: &str = "PubidGost";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:7dad671f4b17ba0cdfcb652795c5128d1b6cedae69f20eb7a6949948f588e23b";
pub const SOURCE_HASH: &str = "d067829f030f27bd387b4c40859702a42c66f236bef5db7b276162982175c3f4";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("gost_word", "gost_word", "string"),
    ("scope_r", "scope_r", "string"),
    ("prefix_text", "prefix_text", "string"),
    ("raw", "raw", "string"),
    ("adopted_raw", "adopted_raw", "string"),
    ("adopted_reference_raw", "adopted_reference_raw", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["gost_word", "scope_r", "prefix_text", "raw", "adopted_raw", "adopted_reference_raw"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["gost_word", "scope_r", "prefix_text", "raw", "adopted_raw", "adopted_reference_raw"];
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
    "rule year_sep_core: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule any_noln_char: branches 1 and 2 are order-dependent (first set not statically known)",
    "rule no_rparen_char: branches 1 and 2 are order-dependent (first set not statically known)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
