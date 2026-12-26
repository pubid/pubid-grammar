//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/asme.json (checksum
//! sha256:849d52386303b2792321552d30f15aeae30c2a94b11b7c0f0af16c2b2d40edbc, source_hash ca815fc0049b1fa1e32820928284821b9c665e62eca05f98150ba4ea1249fcec,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod asme_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "asme";
pub const GRAMMAR: &str = "PubidAsme";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:849d52386303b2792321552d30f15aeae30c2a94b11b7c0f0af16c2b2d40edbc";
pub const SOURCE_HASH: &str = "ca815fc0049b1fa1e32820928284821b9c665e62eca05f98150ba4ea1249fcec";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("designator", "designator", "string"),
    ("designator_code", "designator_code", "raw"),
    ("reaffirmation", "reaffirmation", "raw"),
    ("number", "number", "string"),
    ("ptc_suffix", "ptc_suffix", "string"),
    ("year", "year", "string"),
    ("draft_year", "draft_year", "string"),
    ("csa_number", "csa_number", "string"),
    ("csa_year", "csa_year", "string"),
    ("ref_standard", "ref_standard", "string"),
    ("revision_note", "revision_note", "string"),
    ("language", "language", "string"),
    ("handbook", "handbook", "string"),
    ("supplement_kind", "supplement_kind", "string"),
    ("supplement_number", "supplement_number", "string"),
    ("supplement_date", "supplement_date", "string"),
    ("media", "media", "string"),
    ("designator_lang_suffix", "designator_lang_suffix", "string"),
    ("first_publisher", "first_publisher", "string"),
    ("first_code", "first_code", "string"),
    ("second_publisher", "second_publisher", "string"),
    ("joint_publisher", "joint_publisher", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["designator", "designator_code", "reaffirmation", "number", "ptc_suffix", "year", "draft_year", "csa_number", "csa_year", "ref_standard", "revision_note", "language", "handbook", "supplement_kind", "supplement_number", "supplement_date", "media", "designator_lang_suffix", "first_publisher", "first_code", "second_publisher", "joint_publisher"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["designator", "designator_code", "reaffirmation", "number", "ptc_suffix", "year", "draft_year", "csa_number", "csa_year", "ref_standard", "revision_note", "language", "handbook", "supplement_kind", "supplement_number", "supplement_date", "media", "designator_lang_suffix", "first_publisher", "first_code", "second_publisher", "joint_publisher"];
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
    "rule roman_numeral: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 1 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 2 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 3 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 4 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 5 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 6 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 7 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 7 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 7 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 7 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 8 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 8 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 8 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 10 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 10 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule roman_numeral: branches 11 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 1 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 1 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 1 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 1 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 1 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 1 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 1 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 1 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 2 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 2 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 2 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 2 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 2 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 2 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 2 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 2 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 3 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 3 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 3 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 3 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 3 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 3 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 3 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 3 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 4 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 5 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 6 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 6 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 6 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 6 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 6 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 6 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 7 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 7 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 7 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 7 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 7 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 7 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 8 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 8 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 8 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 8 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 8 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 9 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 9 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 9 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 9 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 10 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 10 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 10 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 11 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 11 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_letter: branches 12 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_tail: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule bpvc_tail: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 1 and 32 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 2 and 32 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 3 and 32 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 4 and 32 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 5 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 5 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 5 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 5 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 6 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 6 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 6 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 7 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 7 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 7 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 8 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 8 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 9 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 11 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 11 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 12 and 13 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 14 and 30 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 14 and 31 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 15 and 16 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 15 and 17 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 15 and 18 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 15 and 19 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 16 and 17 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 16 and 18 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 16 and 19 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 17 and 18 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 17 and 19 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 18 and 19 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 20 and 21 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 20 and 22 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 21 and 22 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 23 and 24 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 23 and 25 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 23 and 40 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 24 and 25 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 24 and 40 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 25 and 40 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 27 and 28 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 30 and 31 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 33 and 34 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 35 and 36 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 37 and 38 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 37 and 39 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule multi_char_code: branches 38 and 39 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule designator: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule year_sep: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement_word: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement_word: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement_word: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement_word: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement_date: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule supplement_tail: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule non_rparen: branches 1 and 2 are order-dependent (first set not statically known)",
    "rule non_rbracket: branches 1 and 2 are order-dependent (first set not statically known)",
    "rule standard_body: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule standard_body: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
