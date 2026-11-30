//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/bipm.json (checksum
//! sha256:00d6573383864ac2f4e282f90a941ca70f3aa55ded55a4b088e9e11ce4bb2fe9, source_hash d928b1fffaaa49e3a0ce1bfc09dc7d0bd989d86c83ce7e020496191bcd7cd8bc,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: drop beside the flavor modules and declare
//! `pub mod bipm_substrate;` in crates/pubid-core/src/lib.rs.
//! The parse lane runs the baked artifact through the
//! parsanol engine — no grammar is re-transcribed here.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use parsanol::PargArtifact;
use serde_json::Value;

pub const FLAVOR: &str = "bipm";
pub const GRAMMAR: &str = "PubidBipm";
pub const ENTRY: &str = "identifier";
pub const SHAPE: &str = "parsanol-tree/v2";
pub const EDITION: u32 = 2;
pub const ARTIFACT_CHECKSUM: &str = "sha256:00d6573383864ac2f4e282f90a941ca70f3aa55ded55a4b088e9e11ce4bb2fe9";
pub const SOURCE_HASH: &str = "d928b1fffaaa49e3a0ce1bfc09dc7d0bd989d86c83ce7e020496191bcd7cd8bc";
pub const COMPILER_VERSION: &str = "1.5.1.0";

/// The artifact's entries; ENTRY is the substrate's parse lane.
pub const ENTRY_NAMES: &[&str] = &["identifier"];

/// M2 — the declared binding table: (capture, path, type), in
/// artifact declaration order. The preprocess hooks are named in
/// the generated bindings table of the schema; the hook bodies
/// stay registry-side (the wiring is mechanical, the function is
/// not).
pub const BINDINGS: &[(&str, &str, &str)] = &[
    ("committee_short", "committee_short", "raw"),
    ("committee_prefixed", "committee_prefixed", "raw"),
    ("committee_long_en", "committee_long_en", "raw"),
    ("committee_long_fr", "committee_long_fr", "raw"),
    ("committee_bare", "committee_bare", "raw"),
    ("meeting_en", "meeting_en", "raw"),
    ("meeting_fr", "meeting_fr", "raw"),
    ("metrologia", "metrologia", "raw"),
    ("si_brochure", "si_brochure", "raw"),
    ("si_brochure_ordinal_edition", "si_brochure_ordinal_edition", "raw"),
    ("si_brochure_bare_edition", "si_brochure_bare_edition", "raw"),
    ("si_brochure_variant", "si_brochure_variant", "raw"),
    ("si_brochure_section", "si_brochure_section", "raw"),
    ("mep", "mep", "raw"),
    ("guide", "guide", "raw"),
    ("group", "group", "string"),
    ("type_word", "type_word", "string"),
    ("number", "number", "string"),
    ("year", "year", "string"),
    ("language", "language", "string"),
    ("volume", "volume", "string"),
    ("issue", "issue", "string"),
    ("article", "article", "string"),
    ("edition", "edition", "string"),
    ("version", "version", "string"),
    ("years", "years", "string"),
    ("variant", "variant", "string"),
    ("part", "part", "string"),
    ("appendix", "appendix", "string"),
    ("annex", "annex", "string"),
    ("mep_code", "mep_code", "string"),
    ("report_code", "report_code", "string"),
    ("guide_kind", "guide_kind", "string"),
    ("ordinal_edition", "ordinal_edition", "string"),
    ("bare_edition", "bare_edition", "string"),
];

/// M2 — the wire keys (the declared paths), declaration order.
pub const WIRE_KEYS: &[&str] = &["committee_short", "committee_prefixed", "committee_long_en", "committee_long_fr", "committee_bare", "meeting_en", "meeting_fr", "metrologia", "si_brochure", "si_brochure_ordinal_edition", "si_brochure_bare_edition", "si_brochure_variant", "si_brochure_section", "mep", "guide", "group", "type_word", "number", "year", "language", "volume", "issue", "article", "edition", "version", "years", "variant", "part", "appendix", "annex", "mep_code", "report_code", "guide_kind", "ordinal_edition", "bare_edition"];

/// M3 — the render-face order. No render spec is declared; this is the capture declaration order and the joins stay hand-side.
pub const RENDER_FACES: &[&str] = &["committee_short", "committee_prefixed", "committee_long_en", "committee_long_fr", "committee_bare", "meeting_en", "meeting_fr", "metrologia", "si_brochure", "si_brochure_ordinal_edition", "si_brochure_bare_edition", "si_brochure_variant", "si_brochure_section", "mep", "guide", "group", "type_word", "number", "year", "language", "volume", "issue", "article", "edition", "version", "years", "variant", "part", "appendix", "annex", "mep_code", "report_code", "guide_kind", "ordinal_edition", "bare_edition"];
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
    "rule connective: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 1 and 2 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 1 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 1 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 1 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 1 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 2 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 2 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 3 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 3 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule group_leading: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 3 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 2 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 4 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 3 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 5 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 4 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 6 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 5 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 7 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 6 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 8 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 9 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 7 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 8 and 10 are order-dependent (shared first bytes; ordered choice is decisive)",
    "rule identifier: branches 8 and 11 are order-dependent (shared first bytes; ordered choice is decisive)",
];

/// M1+M2 — parse and bind through the artifact. `None` on reject.
pub fn parse_bound(artifact: &PargArtifact, input: &str) -> Option<Value> {
    artifact.parse_and_bind(ENTRY, input).ok()
}

/// M5a — the artifact's embedded tests. Empty vector is green.
pub fn run_embedded_tests(artifact: &PargArtifact) -> Vec<String> {
    artifact.run_tests()
}
