//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/iec.json (checksum
//! sha256:ed12e6b4dae2ad504cf99d0de26976dc8b6148e90f8e00ae1b061a010d0650bd, source_hash a73e0ab7762a02d6cc67d9e681a421fbc0dd52a95ff45b0e42077ea48bd659a5,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod iec_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "iec";
pub const GRAMMAR: &str = "PubidIec";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:ed12e6b4dae2ad504cf99d0de26976dc8b6148e90f8e00ae1b061a010d0650bd";
pub const SOURCE_HASH: &str = "a73e0ab7762a02d6cc67d9e681a421fbc0dd52a95ff45b0e42077ea48bd659a5";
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
    ("technical_committee", "technical_committee", "string"),
    ("subcommittee", "subcommittee", "string"),
    ("wd_number", "wd_number", "string"),
    ("wd_language", "wd_language", "string"),
    ("wd_stage", "wd_stage", "string"),
    ("wp_stage", "wp_stage", "string"),
    ("wp_type", "wp_type", "string"),
    ("number_with_part", "number_with_part", "string"),
    ("supp_number_with_part", "supp_number_with_part", "string"),
    ("supp2_number_with_part", "supp2_number_with_part", "string"),
    ("trf_org", "trf_org", "string"),
    ("stage_iteration", "stage_iteration", "string"),
    ("supp_stage_iteration", "supp_stage_iteration", "string"),
    ("supp2_stage_iteration", "supp2_stage_iteration", "string"),
    ("undated_marker", "undated_marker", "string"),
    ("supp_undated_marker", "supp_undated_marker", "string"),
    ("supp2_undated_marker", "supp2_undated_marker", "string"),
    ("date", "date", "string"),
    ("supp_date", "supp_date", "string"),
    ("supp2_date", "supp2_date", "string"),
    ("edition", "edition", "string"),
    ("supp_edition", "supp_edition", "string"),
    ("supp2_edition", "supp2_edition", "string"),
    ("supplement_type", "consolidated_supplements[].supplement_type", "string"),
    ("supplement_number", "consolidated_supplements[].supplement_number", "string"),
    ("supplement_year", "consolidated_supplements[].supplement_year", "string"),
    ("vap_suffix", "vap_suffix", "string"),
    ("database", "database", "string"),
    ("type_with_stage", "type_with_stage", "string"),
    ("title", "title", "string"),
    ("legacy_stage", "legacy_stage", "string"),
    ("legacy_supplement_number", "legacy_supplement_number", "string"),
    ("legacy_base_number_with_part", "legacy_base_number_with_part", "string"),
    ("legacy_base_number", "legacy_base_number", "string"),
    ("legacy_base_part", "legacy_base_part", "string"),
    ("legacy_copublisher", "legacy_copublisher", "string"),
    ("supp_type_with_stage", "supp_type_with_stage", "string"),
    ("supp2_type_with_stage", "supp2_type_with_stage", "string"),
    ("supp3_type_with_stage", "supp3_type_with_stage", "string"),
    ("supp3_number_with_part", "supp3_number_with_part", "string"),
    ("supp3_edition", "supp3_edition", "string"),
    ("type_with_stage_fr", "type_with_stage_fr", "string"),
    ("fragment_type", "fragment_type", "string"),
    ("fragment_number", "fragment_number", "string"),
    ("sheet_number", "sheet_number", "string"),
    ("sheet_year", "sheet_year", "string"),
    ("all_parts", "all_parts", "string"),
    ("languages", "languages", "string"),
    ("copublisher", "copublishers[].copublisher", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["publisher", "technical_committee", "subcommittee", "wd_number", "wd_language", "wd_stage", "wp_stage", "wp_type", "number_with_part", "supp_number_with_part", "supp2_number_with_part", "trf_org", "stage_iteration", "supp_stage_iteration", "supp2_stage_iteration", "undated_marker", "supp_undated_marker", "supp2_undated_marker", "date", "supp_date", "supp2_date", "edition", "supp_edition", "supp2_edition", "consolidated_supplements[].supplement_type", "consolidated_supplements[].supplement_number", "consolidated_supplements[].supplement_year", "vap_suffix", "database", "type_with_stage", "title", "legacy_stage", "legacy_supplement_number", "legacy_base_number_with_part", "legacy_base_number", "legacy_base_part", "legacy_copublisher", "supp_type_with_stage", "supp2_type_with_stage", "supp3_type_with_stage", "supp3_number_with_part", "supp3_edition", "type_with_stage_fr", "fragment_type", "fragment_number", "sheet_number", "sheet_year", "all_parts", "languages", "copublishers[].copublisher"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["publisher", "technical_committee", "subcommittee", "wd_number", "wd_language", "wd_stage", "wp_stage", "wp_type", "number_with_part", "supp_number_with_part", "supp2_number_with_part", "trf_org", "stage_iteration", "supp_stage_iteration", "supp2_stage_iteration", "undated_marker", "supp_undated_marker", "supp2_undated_marker", "date", "supp_date", "supp2_date", "edition", "supp_edition", "supp2_edition", "supplement_type", "supplement_number", "supplement_year", "vap_suffix", "database", "type_with_stage", "title", "legacy_stage", "legacy_supplement_number", "legacy_base_number_with_part", "legacy_base_number", "legacy_base_part", "legacy_copublisher", "supp_type_with_stage", "supp2_type_with_stage", "supp3_type_with_stage", "supp3_number_with_part", "supp3_edition", "type_with_stage_fr", "fragment_type", "fragment_number", "sheet_number", "sheet_year", "all_parts", "languages", "copublisher"];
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
    "rule organization: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule organization: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule organization: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule organization: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule organization: branches 4 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule organization: branches 6 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule organization: branches 7 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule tc_type: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule technical_group: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule wp_stage_token: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule wp_stage_token: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule wp_stage_token: branches 1 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule wp_stage_token: branches 1 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule wp_stage_token: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule wp_stage_token: branches 2 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule wp_stage_token: branches 2 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule wp_stage_token: branches 3 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule wp_stage_token: branches 3 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule wp_stage_token: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule number: branches 1 and 5 are order-dependent (first set not statically known)",
    "rule number: branches 2 and 5 are order-dependent (first set not statically known)",
    "rule number: branches 3 and 5 are order-dependent (first set not statically known)",
    "rule number: branches 4 and 5 are order-dependent (first set not statically known)",
    "rule number: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule number: branches 5 and 6 are order-dependent (first set not statically known)",
    "rule vap_code: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule vap_code: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule edition_str: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule edition_str: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule edition_str: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule edition_str: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule edition_str: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule edition_str: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supp_edition_str: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supp_edition_str: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supp_edition_str: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supp_edition_str: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supp_edition_str: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supp_edition_str: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule guide_prefix: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule legacy_dam_token: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 5 are order-dependent (first set not statically known)",
    "rule identifier: branches 1 and 6 are order-dependent (first set not statically known)",
    "rule identifier: branches 1 and 7 are order-dependent (first set not statically known)",
    "rule identifier: branches 1 and 8 are order-dependent (first set not statically known)",
    "rule identifier: branches 1 and 9 are order-dependent (first set not statically known)",
    "rule identifier: branches 1 and 10 are order-dependent (first set not statically known)",
    "rule identifier: branches 1 and 13 are order-dependent (first set not statically known)",
    "rule identifier: branches 1 and 14 are order-dependent (first set not statically known)",
    "rule identifier: branches 1 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 5 are order-dependent (first set not statically known)",
    "rule identifier: branches 2 and 6 are order-dependent (first set not statically known)",
    "rule identifier: branches 2 and 7 are order-dependent (first set not statically known)",
    "rule identifier: branches 2 and 8 are order-dependent (first set not statically known)",
    "rule identifier: branches 2 and 9 are order-dependent (first set not statically known)",
    "rule identifier: branches 2 and 10 are order-dependent (first set not statically known)",
    "rule identifier: branches 2 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 13 are order-dependent (first set not statically known)",
    "rule identifier: branches 2 and 14 are order-dependent (first set not statically known)",
    "rule identifier: branches 2 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 5 are order-dependent (first set not statically known)",
    "rule identifier: branches 3 and 6 are order-dependent (first set not statically known)",
    "rule identifier: branches 3 and 7 are order-dependent (first set not statically known)",
    "rule identifier: branches 3 and 8 are order-dependent (first set not statically known)",
    "rule identifier: branches 3 and 9 are order-dependent (first set not statically known)",
    "rule identifier: branches 3 and 10 are order-dependent (first set not statically known)",
    "rule identifier: branches 3 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 13 are order-dependent (first set not statically known)",
    "rule identifier: branches 3 and 14 are order-dependent (first set not statically known)",
    "rule identifier: branches 3 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 4 and 5 are order-dependent (first set not statically known)",
    "rule identifier: branches 4 and 6 are order-dependent (first set not statically known)",
    "rule identifier: branches 4 and 7 are order-dependent (first set not statically known)",
    "rule identifier: branches 4 and 8 are order-dependent (first set not statically known)",
    "rule identifier: branches 4 and 9 are order-dependent (first set not statically known)",
    "rule identifier: branches 4 and 10 are order-dependent (first set not statically known)",
    "rule identifier: branches 4 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 13 are order-dependent (first set not statically known)",
    "rule identifier: branches 4 and 14 are order-dependent (first set not statically known)",
    "rule identifier: branches 4 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 5 and 6 are order-dependent (first set not statically known)",
    "rule identifier: branches 5 and 7 are order-dependent (first set not statically known)",
    "rule identifier: branches 5 and 8 are order-dependent (first set not statically known)",
    "rule identifier: branches 5 and 9 are order-dependent (first set not statically known)",
    "rule identifier: branches 5 and 10 are order-dependent (first set not statically known)",
    "rule identifier: branches 5 and 11 are order-dependent (first set not statically known)",
    "rule identifier: branches 5 and 12 are order-dependent (first set not statically known)",
    "rule identifier: branches 5 and 13 are order-dependent (first set not statically known)",
    "rule identifier: branches 5 and 14 are order-dependent (first set not statically known)",
    "rule identifier: branches 5 and 15 are order-dependent (first set not statically known)",
    "rule identifier: branches 5 and 16 are order-dependent (first set not statically known)",
    "rule identifier: branches 5 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 6 and 7 are order-dependent (first set not statically known)",
    "rule identifier: branches 6 and 8 are order-dependent (first set not statically known)",
    "rule identifier: branches 6 and 9 are order-dependent (first set not statically known)",
    "rule identifier: branches 6 and 10 are order-dependent (first set not statically known)",
    "rule identifier: branches 6 and 11 are order-dependent (first set not statically known)",
    "rule identifier: branches 6 and 12 are order-dependent (first set not statically known)",
    "rule identifier: branches 6 and 13 are order-dependent (first set not statically known)",
    "rule identifier: branches 6 and 14 are order-dependent (first set not statically known)",
    "rule identifier: branches 6 and 15 are order-dependent (first set not statically known)",
    "rule identifier: branches 6 and 16 are order-dependent (first set not statically known)",
    "rule identifier: branches 6 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 7 and 8 are order-dependent (first set not statically known)",
    "rule identifier: branches 7 and 9 are order-dependent (first set not statically known)",
    "rule identifier: branches 7 and 10 are order-dependent (first set not statically known)",
    "rule identifier: branches 7 and 11 are order-dependent (first set not statically known)",
    "rule identifier: branches 7 and 12 are order-dependent (first set not statically known)",
    "rule identifier: branches 7 and 13 are order-dependent (first set not statically known)",
    "rule identifier: branches 7 and 14 are order-dependent (first set not statically known)",
    "rule identifier: branches 7 and 15 are order-dependent (first set not statically known)",
    "rule identifier: branches 7 and 16 are order-dependent (first set not statically known)",
    "rule identifier: branches 7 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 8 and 9 are order-dependent (first set not statically known)",
    "rule identifier: branches 8 and 10 are order-dependent (first set not statically known)",
    "rule identifier: branches 8 and 11 are order-dependent (first set not statically known)",
    "rule identifier: branches 8 and 12 are order-dependent (first set not statically known)",
    "rule identifier: branches 8 and 13 are order-dependent (first set not statically known)",
    "rule identifier: branches 8 and 14 are order-dependent (first set not statically known)",
    "rule identifier: branches 8 and 15 are order-dependent (first set not statically known)",
    "rule identifier: branches 8 and 16 are order-dependent (first set not statically known)",
    "rule identifier: branches 8 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 9 and 10 are order-dependent (first set not statically known)",
    "rule identifier: branches 9 and 11 are order-dependent (first set not statically known)",
    "rule identifier: branches 9 and 12 are order-dependent (first set not statically known)",
    "rule identifier: branches 9 and 13 are order-dependent (first set not statically known)",
    "rule identifier: branches 9 and 14 are order-dependent (first set not statically known)",
    "rule identifier: branches 9 and 15 are order-dependent (first set not statically known)",
    "rule identifier: branches 9 and 16 are order-dependent (first set not statically known)",
    "rule identifier: branches 9 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 10 and 11 are order-dependent (first set not statically known)",
    "rule identifier: branches 10 and 12 are order-dependent (first set not statically known)",
    "rule identifier: branches 10 and 13 are order-dependent (first set not statically known)",
    "rule identifier: branches 10 and 14 are order-dependent (first set not statically known)",
    "rule identifier: branches 10 and 15 are order-dependent (first set not statically known)",
    "rule identifier: branches 10 and 16 are order-dependent (first set not statically known)",
    "rule identifier: branches 10 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 11 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 11 and 13 are order-dependent (first set not statically known)",
    "rule identifier: branches 11 and 14 are order-dependent (first set not statically known)",
    "rule identifier: branches 11 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 11 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 11 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 12 and 13 are order-dependent (first set not statically known)",
    "rule identifier: branches 12 and 14 are order-dependent (first set not statically known)",
    "rule identifier: branches 12 and 15 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 12 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 12 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 13 and 14 are order-dependent (first set not statically known)",
    "rule identifier: branches 13 and 15 are order-dependent (first set not statically known)",
    "rule identifier: branches 13 and 16 are order-dependent (first set not statically known)",
    "rule identifier: branches 13 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 14 and 15 are order-dependent (first set not statically known)",
    "rule identifier: branches 14 and 16 are order-dependent (first set not statically known)",
    "rule identifier: branches 14 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 15 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 15 and 17 are order-dependent (first set not statically known)",
    "rule identifier: branches 16 and 17 are order-dependent (first set not statically known)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
