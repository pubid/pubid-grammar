//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/api.json (checksum
//! sha256:411aac490fdf89087645071d25609a465dee00c1201399faa667ce639c883b49, source_hash 4e769e8a08fb39c054c156e4393a9f0146dde15bcc04d7e1a6e4007b8980c697,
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
pub const ARTIFACT_CHECKSUM: &str = "sha256:411aac490fdf89087645071d25609a465dee00c1201399faa667ce639c883b49";
pub const SOURCE_HASH: &str = "4e769e8a08fb39c054c156e4393a9f0146dde15bcc04d7e1a6e4007b8980c697";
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
    ("section", "section", "string"),
    ("subsection", "subsection", "string"),
    ("year", "year", "string"),
    ("second_year", "second_year", "string"),
    ("number", "number", "string"),
    ("part", "part", "string"),
    ("second_number", "second_number", "string"),
    ("second_part", "second_part", "string"),
    ("part_number", "part_number", "string"),
    ("second_part_number", "second_part_number", "string"),
    ("edition_number", "edition_number", "string"),
    ("addendum", "addendum", "string"),
    ("errata", "errata", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["type", "second_type", "chapter", "section", "subsection", "year", "second_year", "number", "part", "second_number", "second_part", "part_number", "second_part_number", "edition_number", "addendum", "errata"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["type", "second_type", "chapter", "section", "subsection", "year", "second_year", "number", "part", "second_number", "second_part", "part_number", "second_part_number", "edition_number", "addendum", "errata"];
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
    "rule chapter_word: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule chapter_word: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule chapter_word: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule part_word: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule part_word: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule part_word: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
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
