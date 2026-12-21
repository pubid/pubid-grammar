//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/cen_pfs.json (checksum
//! sha256:3640071f6015663c67ccfe1ad2d20400f092183127cc47dd7adac05672755a45, source_hash 689fae201245b2339b24a571dcaff2944a6541d06f4c396e3ad0acdd2a0dccdd,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod cen_pfs_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "cen_pfs";
pub const GRAMMAR: &str = "PubidCenPfs";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:3640071f6015663c67ccfe1ad2d20400f092183127cc47dd7adac05672755a45";
pub const SOURCE_HASH: &str = "689fae201245b2339b24a571dcaff2944a6541d06f4c396e3ad0acdd2a0dccdd";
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
    ("copublisher", "copublisher", "string"),
    ("copublisher", "copublishers[].copublisher", "string"),
    ("stage", "stage", "string"),
    ("type", "type", "string"),
    ("guide", "guide", "string"),
    ("number", "number", "string"),
    ("part_separator", "part_separator", "string"),
    ("part", "part", "string"),
    ("sheet", "sheet", "string"),
    ("version", "version", "string"),
    ("year", "year", "string"),
    ("interpretation_sheet_separator", "interpretation_sheet_separator", "string"),
    ("interpretation_sheet", "interpretation_sheet", "string"),
    ("interpretation_sheet_year_separator", "interpretation_sheet_year_separator", "string"),
    ("interpretation_sheet_year", "interpretation_sheet_year", "string"),
    ("draft_amendment_separator", "draft_amendment_separator", "string"),
    ("draft_amendment_stage", "draft_amendment_stage", "string"),
    ("draft_amendment_number", "draft_amendment_number", "string"),
    ("draft_amendment_year_separator", "draft_amendment_year_separator", "string"),
    ("draft_amendment_year", "draft_amendment_year", "string"),
    ("adopted", "adopted", "string"),
    ("fragment_number", "fragment_number", "string"),
    ("supplement", "supplements[].supplement", "raw"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["publisher", "copublisher", "copublishers[].copublisher", "stage", "type", "guide", "number", "part_separator", "part", "sheet", "version", "year", "interpretation_sheet_separator", "interpretation_sheet", "interpretation_sheet_year_separator", "interpretation_sheet_year", "draft_amendment_separator", "draft_amendment_stage", "draft_amendment_number", "draft_amendment_year_separator", "draft_amendment_year", "adopted", "fragment_number", "supplements[].supplement"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["publisher", "copublisher", "copublisher", "stage", "type", "guide", "number", "part_separator", "part", "sheet", "version", "year", "interpretation_sheet_separator", "interpretation_sheet", "interpretation_sheet_year_separator", "interpretation_sheet_year", "draft_amendment_separator", "draft_amendment_stage", "draft_amendment_number", "draft_amendment_year_separator", "draft_amendment_year", "adopted", "fragment_number", "supplement"];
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
