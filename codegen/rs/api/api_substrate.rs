//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/api.json (checksum
//! sha256:d27516d0436cfa6e3fb9a3a5e3abcf2e7146e3899818d0cab6b4b05c62257bc1, source_hash 6579d647d13eb7214e6bfc1321caf305b9cd54428b158cc219ec1857a20a7709,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod api_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "api";
pub const GRAMMAR: &str = "PubidApi";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:d27516d0436cfa6e3fb9a3a5e3abcf2e7146e3899818d0cab6b4b05c62257bc1";
pub const SOURCE_HASH: &str = "6579d647d13eb7214e6bfc1321caf305b9cd54428b158cc219ec1857a20a7709";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("type", "type", "string"),
    ("second_type", "second_type", "string"),
    ("chapter", "chapter", "string"),
    ("chapter_label", "chapter_label", "string"),
    ("section", "section", "string"),
    ("subsection", "subsection", "string"),
    ("subsubsection", "subsubsection", "string"),
    ("year", "year", "string"),
    ("second_year", "second_year", "string"),
    ("year_separator", "year_separator", "string"),
    ("number", "number", "string"),
    ("part", "part", "string"),
    ("second_number", "second_number", "string"),
    ("second_part", "second_part", "string"),
    ("part_number", "part_number", "string"),
    ("part_separator", "part_separator", "string"),
    ("second_part_number", "second_part_number", "string"),
    ("edition_text", "edition_text", "string"),
    ("supplement_word", "supplement_word", "string"),
    ("supplement_number", "supplement_number", "string"),
    ("supplement_date", "supplement_date", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["type", "second_type", "chapter", "chapter_label", "section", "subsection", "subsubsection", "year", "second_year", "year_separator", "number", "part", "second_number", "second_part", "part_number", "part_separator", "second_part_number", "edition_text", "supplement_word", "supplement_number", "supplement_date"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["type", "second_type", "chapter", "chapter_label", "section", "subsection", "subsubsection", "year", "second_year", "year_separator", "number", "part", "second_number", "second_part", "part_number", "part_separator", "second_part_number", "edition_text", "supplement_word", "supplement_number", "supplement_date"];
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
    "rule type_word: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 5 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 5 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 5 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 5 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 6 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 6 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 6 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 7 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 7 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 7 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 8 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 8 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 9 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 11 and 12 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 13 and 14 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 16 and 17 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 16 and 18 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule type_word: branches 17 and 18 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule chapter_keyword: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule chapter_keyword: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule chapter_keyword: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule chapter_keyword: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule chapter_keyword: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule chapter_keyword: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
