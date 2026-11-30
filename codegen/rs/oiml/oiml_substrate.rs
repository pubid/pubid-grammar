//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/oiml.json (checksum
//! sha256:3daf5139cbb831b87c8829558b36d1c5884824298c47ba02e2d8e590999ddc89, source_hash f0e077831923b3f664d772c035f33738a1d4d564611947cdd9b0295f7583f6c4,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod oiml_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "oiml";
pub const GRAMMAR: &str = "PubidOiml";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:3daf5139cbb831b87c8829558b36d1c5884824298c47ba02e2d8e590999ddc89";
pub const SOURCE_HASH: &str = "f0e077831923b3f664d772c035f33738a1d4d564611947cdd9b0295f7583f6c4";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("base", "base", "raw"),
    ("base_code", "base_code", "raw"),
    ("doc_number", "number", "string"),
    ("supplement_number", "number", "string"),
    ("part", "part", "string"),
    ("subpart", "subpart", "string"),
    ("code_suffix", "code_suffix", "string"),
    ("space_suffix", "space_suffix", "string"),
    ("publisher", "publisher", "string"),
    ("type", "type", "string"),
    ("doc_year", "year", "string"),
    ("supplement_year", "year", "string"),
    ("issue", "issue", "string"),
    ("sequence", "sequence", "string"),
    ("volume_roman", "volume_roman", "string"),
    ("issue_arabic", "issue_arabic", "string"),
    ("article_id", "article_id", "string"),
    ("language", "language", "string"),
    ("space_before_lang", "space_before_lang", "string"),
    ("edition", "edition", "string"),
    ("iteration", "iteration", "string"),
    ("stage", "stage", "string"),
    ("amd_marker", "amd_marker", "string"),
    ("doc_edition_format", "edition_format", "string"),
    ("supplement_edition_format", "edition_format", "string"),
    ("trailing_marker", "trailing_marker", "string"),
    ("plus_marker", "plus_marker", "string"),
    ("annex_marker", "annex_marker", "string"),
    ("annex_letter", "annex_letter", "string"),
    ("cs_series", "cs_series", "string"),
    ("cs_family", "cs_family", "string"),
    ("cs_separator", "cs_separator", "string"),
    ("cs_amendment", "cs_amendment", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["base", "base_code", "number", "number", "part", "subpart", "code_suffix", "space_suffix", "publisher", "type", "year", "year", "issue", "sequence", "volume_roman", "issue_arabic", "article_id", "language", "space_before_lang", "edition", "iteration", "stage", "amd_marker", "edition_format", "edition_format", "trailing_marker", "plus_marker", "annex_marker", "annex_letter", "cs_series", "cs_family", "cs_separator", "cs_amendment"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["base", "base_code", "doc_number", "supplement_number", "part", "subpart", "code_suffix", "space_suffix", "publisher", "type", "doc_year", "supplement_year", "issue", "sequence", "volume_roman", "issue_arabic", "article_id", "language", "space_before_lang", "edition", "iteration", "stage", "amd_marker", "doc_edition_format", "supplement_edition_format", "trailing_marker", "plus_marker", "annex_marker", "annex_letter", "cs_series", "cs_family", "cs_separator", "cs_amendment"];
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
    "rule roman_numeral: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule full_number: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule full_number: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule full_number: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule full_number_plain: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule full_number_plain: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule full_number_plain: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule date: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule date: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule date: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule date_plain: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule date_plain: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule date_plain: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule lang_multi_oiml: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule lang_multi_oiml: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule lang_multi_oiml: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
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
