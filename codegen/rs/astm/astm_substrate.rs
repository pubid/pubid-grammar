//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/astm.json (checksum
//! sha256:40f66e221cbb36cf46b7359331e7f46e6446a49ec703982f3b9cc0dca2e0cd67, source_hash e9965bd30c3b87c3663c2c78fd143367c8b6db270ba17f2fd194e5353f4ca8f8,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod astm_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "astm";
pub const GRAMMAR: &str = "PubidAstm";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:40f66e221cbb36cf46b7359331e7f46e6446a49ec703982f3b9cc0dca2e0cd67";
pub const SOURCE_HASH: &str = "e9965bd30c3b87c3663c2c78fd143367c8b6db270ba17f2fd194e5353f4ca8f8";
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
    ("letter", "letter", "string"),
    ("year", "year", "string"),
    ("reapproval", "reapproval", "string"),
    ("edition_number", "edition_number", "string"),
    ("edition_ordinal", "edition_ordinal", "string"),
    ("sub_year", "sub_year", "string"),
    ("format_suffix", "format_suffix", "string"),
    ("supplement", "supplement", "string"),
    ("type", "type", "string"),
    ("committee", "committee", "string"),
    ("number", "number", "string"),
    ("tp_designation", "tp_designation", "string"),
    ("suffix", "suffix", "string"),
    ("subseries", "subseries", "string"),
    ("hol_suffix", "hol_suffix", "string"),
    ("designation", "designation", "string"),
    ("ea_suffix", "ea_suffix", "string"),
    ("dvd_suffix", "dvd_suffix", "string"),
    ("dual_m", "dual_m", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["publisher", "letter", "year", "reapproval", "edition_number", "edition_ordinal", "sub_year", "format_suffix", "supplement", "type", "committee", "number", "tp_designation", "suffix", "subseries", "hol_suffix", "designation", "ea_suffix", "dvd_suffix", "dual_m"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["publisher", "letter", "year", "reapproval", "edition_number", "edition_ordinal", "sub_year", "format_suffix", "supplement", "type", "committee", "number", "tp_designation", "suffix", "subseries", "hol_suffix", "designation", "ea_suffix", "dvd_suffix", "dual_m"];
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
    "rule dash: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule dash: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule non_hash: branches 1 and 2 are order-dependent (first set not statically known)",
    "rule copublished_code: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 8 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
