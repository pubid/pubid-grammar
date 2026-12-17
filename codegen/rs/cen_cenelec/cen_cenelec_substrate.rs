//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/cen_cenelec.json (checksum
//! sha256:75e9ca4761b22b0364f808a43038c5e63750d8b42a010280f9cc295e3128d33e, source_hash db66ed2370741817168c3c642584e8352df827d8ca38d13f3138a8ad7352177b,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod cen_cenelec_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "cen_cenelec";
pub const GRAMMAR: &str = "PubidCenCenelec";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:75e9ca4761b22b0364f808a43038c5e63750d8b42a010280f9cc295e3128d33e";
pub const SOURCE_HASH: &str = "db66ed2370741817168c3c642584e8352df827d8ca38d13f3138a8ad7352177b";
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
    ("type_with_stage", "type_with_stage", "string"),
    ("type", "type", "string"),
    ("number", "number", "string"),
    ("version", "version", "string"),
    ("range_end", "range_end", "string"),
    ("bundle_number", "bundle_numbers[].bundle_number", "string"),
    ("range_sep", "range_sep", "string"),
    ("sheet_number", "sheet_number", "string"),
    ("part", "parts[].part", "string"),
    ("part_separator", "parts[].part_separator", "string"),
    ("sheet", "sheet", "string"),
    ("year", "year", "string"),
    ("adopted_string", "adopted_string", "string"),
    ("edition", "edition", "string"),
    ("amendment_number", "amendment_number", "string"),
    ("amendment_year", "amendment_year", "string"),
    ("fragment_number", "fragment_number", "string"),
    ("supplement", "supplements[].supplement", "raw"),
    ("interpretation_sheet", "interpretation_sheet", "string"),
    ("interpretation_sheet_year", "interpretation_sheet_year", "string"),
    ("interpretation_sheet_separator", "interpretation_sheet_separator", "string"),
    ("interpretation_sheet_year_separator", "interpretation_sheet_year_separator", "string"),
    ("draft_amendment_stage", "draft_amendment_stage", "string"),
    ("draft_amendment_number", "draft_amendment_number", "string"),
    ("draft_amendment_year", "draft_amendment_year", "string"),
    ("draft_amendment_separator", "draft_amendment_separator", "string"),
    ("draft_amendment_year_separator", "draft_amendment_year_separator", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["publisher", "copublishers[].copublisher", "type_with_stage", "type", "number", "version", "range_end", "bundle_numbers[].bundle_number", "range_sep", "sheet_number", "parts[].part", "parts[].part_separator", "sheet", "year", "adopted_string", "edition", "amendment_number", "amendment_year", "fragment_number", "supplements[].supplement", "interpretation_sheet", "interpretation_sheet_year", "interpretation_sheet_separator", "interpretation_sheet_year_separator", "draft_amendment_stage", "draft_amendment_number", "draft_amendment_year", "draft_amendment_separator", "draft_amendment_year_separator"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["publisher", "copublisher", "type_with_stage", "type", "number", "version", "range_end", "bundle_number", "range_sep", "sheet_number", "part", "part_separator", "sheet", "year", "adopted_string", "edition", "amendment_number", "amendment_year", "fragment_number", "supplement", "interpretation_sheet", "interpretation_sheet_year", "interpretation_sheet_separator", "interpretation_sheet_year_separator", "draft_amendment_stage", "draft_amendment_number", "draft_amendment_year", "draft_amendment_separator", "draft_amendment_year_separator"];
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
    "rule publisher: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule publisher: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule publisher: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule date: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule fragment_identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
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
