//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/eu.json (checksum
//! sha256:61e9aa6cae956dd9082e46d3129fd886eb78d5664491f1b6864c4cc1e729ff40, source_hash 5adb915dde94053a07f7e50e1e24395f39e22cbed6edc0214dfb4254decb5873,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod eu_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "eu";
pub const GRAMMAR: &str = "PubidEu";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:61e9aa6cae956dd9082e46d3129fd886eb78d5664491f1b6864c4cc1e729ff40";
pub const SOURCE_HASH: &str = "5adb915dde94053a07f7e50e1e24395f39e22cbed6edc0214dfb4254decb5873";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("prefix", "prefix", "string"),
    ("type_word", "type_word", "string"),
    ("family", "family", "string"),
    ("family_suffix", "family_suffix", "string"),
    ("no", "no", "string"),
    ("first", "first", "string"),
    ("second", "second", "string"),
    ("celex_letter", "celex_letter", "string"),
    ("eli_type", "eli_type", "string"),
    ("year", "year", "string"),
    ("number", "number", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["prefix", "type_word", "family", "family_suffix", "no", "first", "second", "celex_letter", "eli_type", "year", "number"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["prefix", "type_word", "family", "family_suffix", "no", "first", "second", "celex_letter", "eli_type", "year", "number"];
/// The declared render spec variants, executable through the engine.
pub const RENDER_FACES_DECLARED: &[&str] = &[];
/// M4 — the declared derive (URN) template, or None when the
/// flavor declares none (composition stays hand-side).
pub const URN_TEMPLATE: Option<&str> = None;
/// The declared derive spec names, executable through the engine.
pub const DERIVE_DECLARED: &[&str] = &[];



/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
