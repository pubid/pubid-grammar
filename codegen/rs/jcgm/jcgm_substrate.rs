//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/jcgm.json (checksum
//! sha256:5ac40a6338e3eda123dc24a707f87b5d58df95455e2142ca61d6116e6c881809, source_hash 91a5cce3fe536a3721992fc1445b030671989ab3186309935d809a1fdb57898e,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod jcgm_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "jcgm";
pub const GRAMMAR: &str = "PubidJcgm";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:5ac40a6338e3eda123dc24a707f87b5d58df95455e2142ca61d6116e6c881809";
pub const SOURCE_HASH: &str = "91a5cce3fe536a3721992fc1445b030671989ab3186309935d809a1fdb57898e";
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
    ("number", "number", "string"),
    ("gum_number", "gum_number", "string"),
    ("date", "date", "string"),
    ("supp_number", "supp_number", "string"),
    ("supp_date", "supp_date", "string"),
    ("languages", "languages", "string"),
    ("type_with_stage", "type_with_stage", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["publisher", "number", "gum_number", "date", "supp_number", "supp_date", "languages", "type_with_stage"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["publisher", "number", "gum_number", "date", "supp_number", "supp_date", "languages", "type_with_stage"];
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
    "rule identifier: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 1 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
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
