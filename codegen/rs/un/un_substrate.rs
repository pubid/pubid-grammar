//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/un.json (checksum
//! sha256:3101857be952cee9e602ce9f19d18365d47c5178b40f342b05dd2d5801c2c0fb, source_hash ba53a065d999fb151e5b557dafbf245bcb4d8a6948017b198444242eee47fcfb,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod un_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "un";
pub const GRAMMAR: &str = "PubidUn";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:3101857be952cee9e602ce9f19d18365d47c5178b40f342b05dd2d5801c2c0fb";
pub const SOURCE_HASH: &str = "ba53a065d999fb151e5b557dafbf245bcb4d8a6948017b198444242eee47fcfb";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("token", "token[].token", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["token[].token"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["token"];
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
