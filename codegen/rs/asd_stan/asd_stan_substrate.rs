//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/asd_stan.json (checksum
//! sha256:89ffde921abcd8cf22dbc01f08e71273868f568912536ec037db31c40ddb298a, source_hash 520e47a6d46e5d7ae5eaf7c1c8bfdf9af71dc6c5d7af2a1f73d59a14fbd9b48f,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod asd_stan_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "asd_stan";
pub const GRAMMAR: &str = "PubidAsdStan";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:89ffde921abcd8cf22dbc01f08e71273868f568912536ec037db31c40ddb298a";
pub const SOURCE_HASH: &str = "520e47a6d46e5d7ae5eaf7c1c8bfdf9af71dc6c5d7af2a1f73d59a14fbd9b48f";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("european_type", "european_type", "string"),
    ("number", "number", "string"),
    ("year", "year", "string"),
    ("date_separator", "date_separator", "string"),
    ("provisional_edition", "provisional_edition", "string"),
    ("corrigendum_separator", "corrigendum_separator", "string"),
    ("corrigendum", "corrigendum", "string"),
    ("corrigendum_number", "corrigendum_number", "string"),
    ("publisher_prefix", "publisher_prefix", "string"),
    ("code_separator", "code_separator", "string"),
    ("spec_letter", "spec_letter", "string"),
    ("issue_separator", "issue_separator", "string"),
    ("issue_marker", "issue_marker", "string"),
    ("issue", "issue", "string"),
    ("supplement", "supplement", "string"),
    ("ste_marker", "ste_marker", "string"),
    ("sms_marker", "sms_marker", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["european_type", "number", "year", "date_separator", "provisional_edition", "corrigendum_separator", "corrigendum", "corrigendum_number", "publisher_prefix", "code_separator", "spec_letter", "issue_separator", "issue_marker", "issue", "supplement", "ste_marker", "sms_marker"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["european_type", "number", "year", "date_separator", "provisional_edition", "corrigendum_separator", "corrigendum", "corrigendum_number", "publisher_prefix", "code_separator", "spec_letter", "issue_separator", "issue_marker", "issue", "supplement", "ste_marker", "sms_marker"];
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
    "rule identifier: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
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
