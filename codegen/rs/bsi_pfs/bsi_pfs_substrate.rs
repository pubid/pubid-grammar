//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/bsi_pfs.json (checksum
//! sha256:33166021d02708a05f6d7b0e2df37b3332c4241d17833183f3280f389358a7a6, source_hash 2d1197e9940c335e4afd50cc5b315920d05f07059f6d802389579d3782c33236,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod bsi_pfs_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "bsi_pfs";
pub const GRAMMAR: &str = "PubidBsiPfs";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:33166021d02708a05f6d7b0e2df37b3332c4241d17833183f3280f389358a7a6";
pub const SOURCE_HASH: &str = "2d1197e9940c335e4afd50cc5b315920d05f07059f6d802389579d3782c33236";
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
    ("number", "number", "string"),
    ("part", "part", "string"),
    ("year", "year", "string"),
    ("edition", "edition", "string"),
    ("month", "month", "string"),
    ("supplement_code", "supplement_code", "string"),
    ("print_code_sep", "print_code_sep", "string"),
    ("print_code", "print_code", "string"),
    ("reaffirmation_year", "reaffirmation_year", "string"),
    ("separator", "separator", "string"),
    ("addendum_type", "addendum_type", "string"),
    ("addendum_number", "addendum_number", "string"),
    ("addendum_year", "addendum_year", "integer"),
    ("index_format", "index_format", "string"),
    ("issue_number", "issue_number", "string"),
    ("test_series", "test_series", "string"),
    ("test_id", "test_id", "string"),
    ("adopted", "adopted", "string"),
    ("supplement", "supplements[].supplement", "raw"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["publisher", "number", "part", "year", "edition", "month", "supplement_code", "print_code_sep", "print_code", "reaffirmation_year", "separator", "addendum_type", "addendum_number", "addendum_year", "index_format", "issue_number", "test_series", "test_id", "adopted", "supplements[].supplement"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["publisher", "number", "part", "year", "edition", "month", "supplement_code", "print_code_sep", "print_code", "reaffirmation_year", "separator", "addendum_type", "addendum_number", "addendum_year", "index_format", "issue_number", "test_series", "test_id", "adopted", "supplement"];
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
    "rule identifier: branches 1 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
