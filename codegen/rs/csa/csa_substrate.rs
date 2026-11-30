//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/csa.json (checksum
//! sha256:e888d145cfa9c4d0470be66a17c7a3b017320cba3e5ea550dc3eb480b79c24a7, source_hash 34c316c642076e1d45ebe5cca7462303856c43bf1b4c0c50b748800fc4b25720,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod csa_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "csa";
pub const GRAMMAR: &str = "PubidCsa";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:e888d145cfa9c4d0470be66a17c7a3b017320cba3e5ea550dc3eb480b79c24a7";
pub const SOURCE_HASH: &str = "34c316c642076e1d45ebe5cca7462303856c43bf1b4c0c50b748800fc4b25720";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("has_publisher", "has_publisher", "string"),
    ("code", "code", "string"),
    ("no_notation", "no_notation", "string"),
    ("no_number", "no_number", "string"),
    ("year_prefix", "year_prefix", "string"),
    ("colon_format", "colon_format", "string"),
    ("year", "year", "string"),
    ("dash_format", "dash_format", "string"),
    ("amendment_number", "amendment_number", "string"),
    ("amendment_year", "amendment_year", "string"),
    ("series_prefix", "series_prefix", "string"),
    ("series_type", "series_type", "string"),
    ("cec_part", "cec_part", "string"),
    ("adoption_pub", "adoption_pub", "string"),
    ("adoption_org", "adoption_org", "string"),
    ("iso_type", "iso_type", "string"),
    ("adoption_number", "adoption_number", "string"),
    ("adoption_org_with_type", "adoption_org_with_type", "string"),
    ("adoption_year_sep", "adoption_year_sep", "string"),
    ("adoption_year", "adoption_year", "string"),
    ("adoption_amendment", "adoption_amendment", "string"),
    ("adoption_amendment_year", "adoption_amendment_year", "string"),
    ("series", "series", "string"),
    ("plus_separator", "plus_separator", "string"),
    ("reaffirmation_4digit", "reaffirmation_4digit", "string"),
    ("reaffirmation_2digit", "reaffirmation_2digit", "string"),
    ("comma_separator", "comma_separator", "string"),
    ("package_portion", "package_portion", "string"),
    ("part_code", "csa_code_part[].part_code", "string"),
    ("part_year", "csa_code_part[].part_year", "string"),
    ("part_colon_format", "csa_code_part[].part_colon_format", "string"),
    ("part_dash_format", "csa_code_part[].part_dash_format", "string"),
    ("part_year_prefix", "csa_code_part[].part_year_prefix", "string"),
    ("part_no_notation", "csa_code_part[].part_no_notation", "string"),
    ("part_no_number", "csa_code_part[].part_no_number", "string"),
    ("part_series", "part_series", "string"),
    ("part_series_prefix", "part_series_prefix", "string"),
    ("part_has_publisher", "csa_code_part[].part_has_publisher", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["has_publisher", "code", "no_notation", "no_number", "year_prefix", "colon_format", "year", "dash_format", "amendment_number", "amendment_year", "series_prefix", "series_type", "cec_part", "adoption_pub", "adoption_org", "iso_type", "adoption_number", "adoption_org_with_type", "adoption_year_sep", "adoption_year", "adoption_amendment", "adoption_amendment_year", "series", "plus_separator", "reaffirmation_4digit", "reaffirmation_2digit", "comma_separator", "package_portion", "csa_code_part[].part_code", "csa_code_part[].part_year", "csa_code_part[].part_colon_format", "csa_code_part[].part_dash_format", "csa_code_part[].part_year_prefix", "csa_code_part[].part_no_notation", "csa_code_part[].part_no_number", "part_series", "part_series_prefix", "csa_code_part[].part_has_publisher"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["has_publisher", "code", "no_notation", "no_number", "year_prefix", "colon_format", "year", "dash_format", "amendment_number", "amendment_year", "series_prefix", "series_type", "cec_part", "adoption_pub", "adoption_org", "iso_type", "adoption_number", "adoption_org_with_type", "adoption_year_sep", "adoption_year", "adoption_amendment", "adoption_amendment_year", "series", "plus_separator", "reaffirmation_4digit", "reaffirmation_2digit", "comma_separator", "package_portion", "part_code", "part_year", "part_colon_format", "part_dash_format", "part_year_prefix", "part_no_notation", "part_no_number", "part_series", "part_series_prefix", "part_has_publisher"];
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
    "rule code_c_tail: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule code_c_tail: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule code_c_tail: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule cec_part: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule cec_part: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule cec_part: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule cec_part: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule cec_part: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule cec_part: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule trailing_block: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule trailing_block: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule trailing_block: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule trailing_block_part: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule trailing_block_part: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule trailing_block_part: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
