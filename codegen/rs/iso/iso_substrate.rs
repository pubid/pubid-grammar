//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/iso.json (checksum
//! sha256:676c901ed8ef85f659151a40d3704074fb014489988be459327c86fdb1cc33f5, source_hash 2f5eed946f32a00aabd0a8b24d5b0d53bf482ab8c0aa0fd39c9907154d3010bf,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod iso_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "iso";
pub const GRAMMAR: &str = "PubidIso";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:676c901ed8ef85f659151a40d3704074fb014489988be459327c86fdb1cc33f5";
pub const SOURCE_HASH: &str = "2f5eed946f32a00aabd0a8b24d5b0d53bf482ab8c0aa0fd39c9907154d3010bf";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier", "idf.identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("publisher", "publisher", "string"),
    ("publisher", "publisher_name", "string"),
    ("copublishers", "copublishers", "string"),
    ("type_with_stage", "type_with_stage", "string"),
    ("type_with_stage_fr", "type_with_stage_fr", "string"),
    ("base_edition", "base_edition", "string"),
    ("nsb_stage", "nsb_stage", "string"),
    ("nsb_stage_slash", "nsb_stage_slash", "string"),
    ("iso_r_prefix", "iso_r_prefix", "string"),
    ("number_with_part", "number_with_part", "string"),
    ("stage_iteration", "stage_iteration", "string"),
    ("date", "date", "string"),
    ("undated_marker", "undated_marker", "string"),
    ("edition", "edition", "string"),
    ("languages", "languages", "string"),
    ("all_parts", "all_parts", "string"),
    ("year", "year", "string"),
    ("tc_type", "tc_type", "string"),
    ("tc_join", "tc_join", "string"),
    ("tc_number", "tc_number", "string"),
    ("sc_type", "sc_type", "string"),
    ("sc_number", "sc_number", "string"),
    ("wg_type", "wg_type", "string"),
    ("wg_number", "wg_number", "string"),
    ("number", "number", "string"),
    ("subgroup", "subgroup", "string"),
    ("supp_type_with_stage", "supp_type_with_stage", "string"),
    ("supp_number_with_part", "supp_number_with_part", "string"),
    ("supp_stage_iteration", "supp_stage_iteration", "string"),
    ("supp_number", "supp_number", "string"),
    ("supp_date", "supp_date", "string"),
    ("supp_undated_marker", "supp_undated_marker", "string"),
    ("supp2_type_with_stage", "supp2_type_with_stage", "string"),
    ("supp2_number_with_part", "supp2_number_with_part", "string"),
    ("supp2_stage_iteration", "supp2_stage_iteration", "string"),
    ("supp2_number", "supp2_number", "string"),
    ("supp2_date", "supp2_date", "string"),
    ("supp2_undated_marker", "supp2_undated_marker", "string"),
    ("supp2_edition", "supp2_edition", "string"),
    ("supp2_languages", "supp2_languages", "string"),
    ("supp2_all_parts", "supp2_all_parts", "string"),
    ("supp3_type_with_stage", "supp3_type_with_stage", "string"),
    ("supp3_number_with_part", "supp3_number_with_part", "string"),
    ("supp3_stage_iteration", "supp3_stage_iteration", "string"),
    ("supp3_number", "supp3_number", "string"),
    ("supp3_date", "supp3_date", "string"),
    ("supp3_undated_marker", "supp3_undated_marker", "string"),
    ("supp3_edition", "supp3_edition", "string"),
    ("supp3_languages", "supp3_languages", "string"),
    ("supp3_all_parts", "supp3_all_parts", "string"),
    ("isor_supp_type_with_stage", "isor_supp_type_with_stage", "string"),
    ("isor_supp_number_with_part", "isor_supp_number_with_part", "string"),
    ("isor_supp_stage_iteration", "isor_supp_stage_iteration", "string"),
    ("isor_supp_date", "isor_supp_date", "string"),
    ("isor_supp_undated_marker", "isor_supp_undated_marker", "string"),
    ("dsupp_publisher", "dsupp_publisher", "string"),
    ("dsupp_type_with_stage", "dsupp_type_with_stage", "string"),
    ("dsupp_date", "dsupp_date", "string"),
    ("dsupp_undated_marker", "dsupp_undated_marker", "string"),
    ("dsupp_edition", "dsupp_edition", "string"),
    ("dsupp_languages", "dsupp_languages", "string"),
    ("dsupp_all_parts", "dsupp_all_parts", "string"),
    ("bs1_publisher", "bs1_publisher", "string"),
    ("bs1_type_with_stage", "bs1_type_with_stage", "string"),
    ("bs1_date", "bs1_date", "string"),
    ("bs1_undated_marker", "bs1_undated_marker", "string"),
    ("bs2_publisher", "bs2_publisher", "string"),
    ("bs2_type_with_stage", "bs2_type_with_stage", "string"),
    ("bs2_date", "bs2_date", "string"),
    ("bs2_undated_marker", "bs2_undated_marker", "string"),
    ("bs3_publisher", "bs3_publisher", "string"),
    ("bs3_type_with_stage", "bs3_type_with_stage", "string"),
    ("bs3_date", "bs3_date", "string"),
    ("bs3_undated_marker", "bs3_undated_marker", "string"),
    ("idf_publisher", "idf_publisher", "string"),
    ("idf_type_with_stage", "idf_type_with_stage", "string"),
    ("idf_stage_iteration", "idf_stage_iteration", "string"),
    ("idf_number_with_part", "idf_number_with_part", "string"),
    ("idf_date", "idf_date", "string"),
    ("idf_languages", "idf_languages", "string"),
    ("idf_all_parts", "idf_all_parts", "string"),
    ("idf_supp_type_with_stage", "idf_supp_type_with_stage", "string"),
    ("idf_supp_number_with_part2", "idf_supp_number_with_part2", "string"),
    ("idf_supp_stage_iteration2", "idf_supp_stage_iteration2", "string"),
    ("idf_supp_date2", "idf_supp_date2", "string"),
    ("idf_supp_undated_marker", "idf_supp_undated_marker", "string"),
    ("cie_identifier", "cie_identifier", "string"),
    ("ballot_type_with_stage", "ballot_type_with_stage", "string"),
    ("ballot_number", "ballot_number", "string"),
    ("ballot_stamp_number", "ballot_stamp_number", "string"),
    ("ballot_stamp_dot_number", "ballot_stamp_dot_number", "string"),
    ("ballot_stamp_date", "ballot_stamp_date", "string"),
    ("ballot_stamp_undated_marker", "ballot_stamp_undated_marker", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["publisher", "publisher_name", "copublishers", "type_with_stage", "type_with_stage_fr", "base_edition", "nsb_stage", "nsb_stage_slash", "iso_r_prefix", "number_with_part", "stage_iteration", "date", "undated_marker", "edition", "languages", "all_parts", "year", "tc_type", "tc_join", "tc_number", "sc_type", "sc_number", "wg_type", "wg_number", "number", "subgroup", "supp_type_with_stage", "supp_number_with_part", "supp_stage_iteration", "supp_number", "supp_date", "supp_undated_marker", "supp2_type_with_stage", "supp2_number_with_part", "supp2_stage_iteration", "supp2_number", "supp2_date", "supp2_undated_marker", "supp2_edition", "supp2_languages", "supp2_all_parts", "supp3_type_with_stage", "supp3_number_with_part", "supp3_stage_iteration", "supp3_number", "supp3_date", "supp3_undated_marker", "supp3_edition", "supp3_languages", "supp3_all_parts", "isor_supp_type_with_stage", "isor_supp_number_with_part", "isor_supp_stage_iteration", "isor_supp_date", "isor_supp_undated_marker", "dsupp_publisher", "dsupp_type_with_stage", "dsupp_date", "dsupp_undated_marker", "dsupp_edition", "dsupp_languages", "dsupp_all_parts", "bs1_publisher", "bs1_type_with_stage", "bs1_date", "bs1_undated_marker", "bs2_publisher", "bs2_type_with_stage", "bs2_date", "bs2_undated_marker", "bs3_publisher", "bs3_type_with_stage", "bs3_date", "bs3_undated_marker", "idf_publisher", "idf_type_with_stage", "idf_stage_iteration", "idf_number_with_part", "idf_date", "idf_languages", "idf_all_parts", "idf_supp_type_with_stage", "idf_supp_number_with_part2", "idf_supp_stage_iteration2", "idf_supp_date2", "idf_supp_undated_marker", "cie_identifier", "ballot_type_with_stage", "ballot_number", "ballot_stamp_number", "ballot_stamp_dot_number", "ballot_stamp_date", "ballot_stamp_undated_marker"];

/// M3 — the render-face order. The flavor declares its F6 render spec; this is the declared field order.
pub const RENDER_FACES: &[&str] = &["nsb_stage", "nsb_stage_slash", "type_with_stage_fr", "iso_r_prefix", "publisher", "tc_join", "tc_type", "copublishers", "subgroup", "tc_number", "sc_type", "sc_number", "wg_type", "wg_number", "number", "year", "ballot_type_with_stage", "ballot_number", "type_with_stage", "number_with_part", "stage_iteration", "date", "undated_marker", "base_edition", "ballot_stamp_number", "ballot_stamp_date", "ballot_stamp_undated_marker", "ballot_stamp_dot_number", "supp_type_with_stage", "supp_number_with_part", "supp_stage_iteration", "supp_number", "supp_date", "supp_undated_marker", "supp2_type_with_stage", "supp2_number_with_part", "supp2_stage_iteration", "supp2_number", "supp2_date", "supp2_undated_marker", "supp3_type_with_stage", "supp3_number_with_part", "supp3_stage_iteration", "supp3_number", "supp3_date", "supp3_undated_marker", "isor_supp_type_with_stage", "isor_supp_number_with_part", "isor_supp_stage_iteration", "isor_supp_date", "isor_supp_undated_marker", "edition", "languages", "idf_publisher", "idf_type_with_stage", "idf_stage_iteration", "idf_number_with_part", "idf_date", "idf_languages", "idf_all_parts", "cie_identifier", "all_parts", "dsupp_publisher", "dsupp_type_with_stage", "dsupp_date", "dsupp_undated_marker", "dsupp_edition", "dsupp_languages", "dsupp_all_parts", "bs1_publisher", "bs1_type_with_stage", "bs1_date", "bs1_undated_marker", "bs2_publisher", "bs2_type_with_stage", "bs2_date", "bs2_undated_marker", "bs3_publisher", "bs3_type_with_stage", "bs3_date", "bs3_undated_marker"];
/// The declared render spec variants, executable through the engine.
pub const RENDER_FACES_DECLARED: &[&str] = &["default"];
/// M4 — the declared derive (URN) template, or None when the
/// flavor declares none (composition stays hand-side).
pub const URN_TEMPLATE: Option<&str> = Some("urn:iso:std:{number_with_part}:{date}");
/// The declared derive spec names, executable through the engine.
pub const DERIVE_DECLARED: &[&str] = &["urn"];

/// The artifact's ordered-choice advisories (lint), verbatim —
/// ordering is semantic in an ordered-choice grammar.
pub const ORDER_WARNINGS: &[&str] = &[
    "rule dash: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule guide_prefix: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule tc_subcommittee_part: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule iso_r_supplement_separator: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule directives_identifiers: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule directives_identifiers: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule directives_identifiers: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule joint_idf_identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 8 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 8 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 8 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 8 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 8 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 8 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 9 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 9 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 9 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 9 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 9 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 10 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 10 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 10 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 10 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 11 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 11 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 11 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 12 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 12 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 13 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule idf.dash: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule idf.identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
