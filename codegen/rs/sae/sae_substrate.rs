//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/sae.json (checksum
//! sha256:17c743a8add0105d0cb03028d24cfcef9ff365b69b4e6ed9abb3b9739dc768ab, source_hash e4dcbab205047a278d934476939192bffd3a06098460ddcf88302eaccd1e52c9,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod sae_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "sae";
pub const GRAMMAR: &str = "PubidSae";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:17c743a8add0105d0cb03028d24cfcef9ff365b69b4e6ed9abb3b9739dc768ab";
pub const SOURCE_HASH: &str = "e4dcbab205047a278d934476939192bffd3a06098460ddcf88302eaccd1e52c9";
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
    ("number", "number", "string"),
    ("project_code", "project_code", "string"),
    ("dash", "dash", "string"),
    ("tail", "tail", "string"),
    ("part", "part", "string"),
    ("part_tail", "part_tail", "string"),
    ("supplement", "supplement", "string"),
    ("supplement_revision", "supplement_revision", "string"),
    ("material_number", "material_number", "string"),
    ("material_part", "material_part", "string"),
    ("material_part_revision", "material_part_revision", "string"),
    ("appendix", "appendix", "string"),
    ("appendix_revision", "appendix_revision", "string"),
    ("section", "section", "string"),
    ("mark", "mark", "string"),
    ("dot_mark", "dot_mark", "string"),
    ("amendment", "amendment", "string"),
    ("year", "year", "string"),
    ("month", "month", "string"),
    ("publication_year", "publication_year", "string"),
    ("reaffirmation", "reaffirmation", "string"),
    ("supersession", "supersession", "string"),
    ("type_class", "type_class", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["publisher", "type", "number", "project_code", "dash", "tail", "part", "part_tail", "supplement", "supplement_revision", "material_number", "material_part", "material_part_revision", "appendix", "appendix_revision", "section", "mark", "dot_mark", "amendment", "year", "month", "publication_year", "reaffirmation", "supersession", "type_class"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["publisher", "type", "number", "project_code", "dash", "tail", "part", "part_tail", "supplement", "supplement_revision", "material_number", "material_part", "material_part_revision", "appendix", "appendix_revision", "section", "mark", "dot_mark", "amendment", "year", "month", "publication_year", "reaffirmation", "supersession", "type_class"];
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
    "rule family_number: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule stabilised: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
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
