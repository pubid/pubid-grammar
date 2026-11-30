//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/ashrae.json (checksum
//! sha256:45662d5b142a9409250b538902aabf114f43c7adac8cf7b77933779a0aaa41c3, source_hash f243f40eaf76dd9515c112d51b386bc5463c5f0b2c467675b4d56c26be2ac789,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod ashrae_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "ashrae";
pub const GRAMMAR: &str = "PubidAshrae";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:45662d5b142a9409250b538902aabf114f43c7adac8cf7b77933779a0aaa41c3";
pub const SOURCE_HASH: &str = "f243f40eaf76dd9515c112d51b386bc5463c5f0b2c467675b4d56c26be2ac789";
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
    ("type", "type", "string"),
    ("code", "code", "string"),
    ("year", "year", "string"),
    ("suffix", "suffix", "string"),
    ("reaffirmed", "reaffirmed", "string"),
    ("copublisher", "copublisher", "string"),
    ("additional_copublisher", "additional_copublisher", "raw"),
    ("addendum_code", "addendum_code", "string"),
    ("month", "month", "string"),
    ("day", "day", "string"),
    ("errata_year", "errata_year", "string"),
    ("numeric_date", "numeric_date", "string"),
    ("errata_keyword", "errata_keyword", "string"),
    ("optional_suffixes", "optional_suffixes", "string"),
    ("package_description", "package_description", "string"),
    ("package_year", "package_year", "string"),
    ("target_year", "target_year", "string"),
    ("base_publisher", "base_publisher", "string"),
    ("interpretation_keyword", "interpretation_keyword", "string"),
    ("addenda_keyword", "addenda_keyword", "string"),
    ("addendum_keyword", "addendum_keyword", "string"),
    ("addendum_date", "addendum_date", "raw"),
    ("errata_on_addendum", "errata_on_addendum", "raw"),
    ("base", "base", "raw"),
    ("code_with_year", "code_with_year", "raw"),
    ("errata_date", "errata_date", "raw"),
    ("interpretation_identifier", "interpretation_identifier", "raw"),
    ("combined_addenda", "combined_addenda", "raw"),
    ("addenda_package", "addenda_package", "raw"),
    ("publisher_addendum", "publisher_addendum", "raw"),
    ("publisher_base_addendum", "publisher_base_addendum", "raw"),
    ("publisher_addendum_copublisher", "publisher_addendum_copublisher", "raw"),
    ("publisher_addendum_copublisher_no_type", "publisher_addendum_copublisher_no_type", "raw"),
    ("addendum_no_type", "addendum_no_type", "raw"),
    ("addendum", "addendum", "raw"),
    ("standard_addendum", "standard_addendum", "raw"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["publisher", "type", "code", "year", "suffix", "reaffirmed", "copublisher", "additional_copublisher", "addendum_code", "month", "day", "errata_year", "numeric_date", "errata_keyword", "optional_suffixes", "package_description", "package_year", "target_year", "base_publisher", "interpretation_keyword", "addenda_keyword", "addendum_keyword", "addendum_date", "errata_on_addendum", "base", "code_with_year", "errata_date", "interpretation_identifier", "combined_addenda", "addenda_package", "publisher_addendum", "publisher_base_addendum", "publisher_addendum_copublisher", "publisher_addendum_copublisher_no_type", "addendum_no_type", "addendum", "standard_addendum"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["publisher", "type", "code", "year", "suffix", "reaffirmed", "copublisher", "additional_copublisher", "addendum_code", "month", "day", "errata_year", "numeric_date", "errata_keyword", "optional_suffixes", "package_description", "package_year", "target_year", "base_publisher", "interpretation_keyword", "addenda_keyword", "addendum_keyword", "addendum_date", "errata_on_addendum", "base", "code_with_year", "errata_date", "interpretation_identifier", "combined_addenda", "addenda_package", "publisher_addendum", "publisher_base_addendum", "publisher_addendum_copublisher", "publisher_addendum_copublisher_no_type", "addendum_no_type", "addendum", "standard_addendum"];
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
    "rule reaffirmed: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmed: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmed: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmed: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmed: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule reaffirmed: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule month_name: branches 1 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule month_name: branches 1 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule month_name: branches 3 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule month_name: branches 4 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule month_name: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_date: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_date: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_date: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_date_and_suffix: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_date_and_suffix: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_date_and_suffix: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_date_and_suffix: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_date_and_suffix: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_date_and_suffix: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_paren_date: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_paren_date: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_paren_date: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule errata_identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 1 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 1 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 1 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 2 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 2 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 2 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 3 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 3 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 3 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 4 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 5 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule combined_addenda_identifier: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addenda_package_identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addenda_package_identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addenda_package_identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 1 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 1 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 1 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 1 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 1 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 2 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 2 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 2 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 2 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 2 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 3 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 3 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 3 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 3 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 3 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 4 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 4 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 4 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 5 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 5 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 5 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 6 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 6 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 7 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 7 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule addendum_identifier: branches 8 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 7 are order-dependent (first set not statically known)",
    "rule identifier: branches 1 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 7 are order-dependent (first set not statically known)",
    "rule identifier: branches 3 and 7 are order-dependent (first set not statically known)",
    "rule identifier: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 7 are order-dependent (first set not statically known)",
    "rule identifier: branches 4 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 7 are order-dependent (first set not statically known)",
    "rule identifier: branches 5 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 7 are order-dependent (first set not statically known)",
    "rule identifier: branches 6 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 8 are order-dependent (first set not statically known)",
    "rule identifier: branches 7 and 9 are order-dependent (first set not statically known)",
    "rule identifier: branches 7 and 10 are order-dependent (first set not statically known)",
    "rule identifier: branches 8 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 8 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 9 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
