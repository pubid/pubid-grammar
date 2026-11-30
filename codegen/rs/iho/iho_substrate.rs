//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/iho.json (checksum
//! sha256:39261954caade339f4252ec58e6800be17f0d4513887a330c79107109a2e7924, source_hash 6fb1d48de94cddc54c023780391aa204cb9871030afce809040f2aa91ae5f758,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod iho_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "iho";
pub const GRAMMAR: &str = "PubidIho";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:39261954caade339f4252ec58e6800be17f0d4513887a330c79107109a2e7924";
pub const SOURCE_HASH: &str = "6fb1d48de94cddc54c023780391aa204cb9871030afce809040f2aa91ae5f758";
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
    ("number", "number", "string"),
    ("product", "product", "string"),
    ("part", "part", "string"),
    ("part_edition", "part_edition", "string"),
    ("part_year", "part_year", "string"),
    ("annex", "annex", "string"),
    ("annex_edition", "annex_edition", "string"),
    ("annex_year", "annex_year", "string"),
    ("appendix", "appendix", "string"),
    ("appendix_subnumber", "appendix_subnumber", "string"),
    ("appendix_edition", "appendix_edition", "string"),
    ("appendix_year", "appendix_year", "string"),
    ("supplement", "supplement", "string"),
    ("supplement_edition", "supplement_edition", "string"),
    ("supplement_year", "supplement_year", "string"),
    ("edition", "edition", "string"),
    ("edition_shorthand", "edition_shorthand", "string"),
    ("year", "year", "string"),
    ("volume", "volume", "string"),
    ("volume_edition", "volume_edition", "string"),
    ("volume_year", "volume_year", "string"),
    ("issue", "issue", "string"),
    ("spec", "spec", "string"),
    ("spec_sub", "spec_sub", "string"),
    ("spec_variant", "spec_variant", "string"),
    ("spec_part", "spec_part", "string"),
    ("spec_section", "spec_section", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["type", "number", "product", "part", "part_edition", "part_year", "annex", "annex_edition", "annex_year", "appendix", "appendix_subnumber", "appendix_edition", "appendix_year", "supplement", "supplement_edition", "supplement_year", "edition", "edition_shorthand", "year", "volume", "volume_edition", "volume_year", "issue", "spec", "spec_sub", "spec_variant", "spec_part", "spec_section"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["type", "number", "product", "part", "part_edition", "part_year", "annex", "annex_edition", "annex_year", "appendix", "appendix_subnumber", "appendix_edition", "appendix_year", "supplement", "supplement_edition", "supplement_year", "edition", "edition_shorthand", "year", "volume", "volume_edition", "volume_year", "issue", "spec", "spec_sub", "spec_variant", "spec_part", "spec_section"];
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
    "rule volume_issue: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier_entry: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
