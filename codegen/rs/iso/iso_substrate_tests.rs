//! GENERATED FILE — do not edit. Emitted by pubid-grammar
//! `scripts/codegen` (pubid/pubid-grammar#158) from
//! artifacts/iso.json (checksum
//! sha256:c6278ad441dea1fb589af5712e4e3ecb0aad5f7754bd79403d2e472e470ae653, source_hash 2592be7ff04c062628afc2f087ab4782809de23f9d889fc463a0fa52eb633c3f,
//! compiler_version 1.5.1.0).
//!
//! Wire-up: declare `#[cfg(test)] mod iso_substrate_tests;` beside
//! `pub mod iso_substrate;` in crates/pubid-core/src/lib.rs.
//! The M5b conformance scaffold: the corpus gate (every frozen
//! case re-parses to the native bound map), the embedded smoke.
//! The artifact + corpus come from PARG_ARTIFACT_DIR /
//! PARG_CORPORA_DIR (the pubid-grammar checkout) — the same
//! convention as the grammar CI's Rust leg.
//! The mechanical/semantic split is docs/CODEGEN-SPEC.md; the
//! hand flavor module imports this substrate and carries only
//! the semantic delta (docs/CODEGEN-SPEC.md section 3).
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::artifact::load_artifact;
use crate::iso_substrate as substrate;

/// Key-order-insensitive compare (the corpus-parity convention):
/// Ruby's JSON.generate preserves insertion order, serde does
/// not, so key order is not a drift signal.
fn canon(node: &Value) -> Value {
    match node {
        Value::Array(items) => {
            Value::Array(items.iter().map(canon).collect())
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut out = serde_json::Map::new();
            for key in keys {
                out.insert(key.clone(), canon(&map[key]));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

fn same(a: &Value, b: &Value) -> bool {
    serde_json::to_string(&canon(a)).unwrap() == serde_json::to_string(&canon(b)).unwrap()
}

fn brief(value: &Value) -> String {
    let text = serde_json::to_string(&canon(value)).unwrap();
    text.chars().take(240).collect()
}

fn env_dir(name: &str, sibling: &str) -> Option<PathBuf> {
    std::env::var(name).ok().map(PathBuf::from).or_else(|| {
        let dir = Path::new(sibling).to_path_buf();
        dir.is_dir().then_some(dir)
    })
}

fn corpus_path() -> Option<PathBuf> {
    let corpora = env_dir("PARG_CORPORA_DIR", "../pubid-grammar/corpora")?;
    let path = corpora.join(substrate::FLAVOR).join("corpus.json");
    path.is_file().then_some(path)
}

/// The frozen corpus cases, or None when the corpus is
/// absent (or carries no rows — nothing is frozen there).
fn corpus_cases() -> Option<Vec<Value>> {
    let path = corpus_path()?;
    let corpus: Value =
        serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    corpus["cases"].as_array().cloned()
}

fn artifact() -> Option<parsanol::PargArtifact> {
    let dir = env_dir("PARG_ARTIFACT_DIR", "../pubid-grammar/artifacts")?;
    load_artifact(dir.join(format!("{}.json", substrate::FLAVOR))).ok()
}
#[test]
fn freshness_envelope() {
    assert!(!substrate::ARTIFACT_CHECKSUM.is_empty());
    assert!(!substrate::SOURCE_HASH.is_empty(), "source_hash must be present");
    assert!(!substrate::COMPILER_VERSION.is_empty(), "compiler_version must be present");
    assert!(substrate::ENTRY_NAMES.contains(&substrate::ENTRY));
}

#[test]
fn embedded_tests_green() {
    let some_artifact = artifact().expect("PARG_ARTIFACT_DIR (or the sibling checkout) must carry the artifact");
    assert!(
        substrate::run_embedded_tests(&some_artifact).is_empty(),
        "embedded tests must run green"
    );
}

#[test]
fn accept_rows_reproduce_the_native_bound_map() {
    let cases = match corpus_cases() {
        Some(cases) if !cases.is_empty() => cases,
        // An empty (or absent) corpus freezes nothing: the
        // gate has no rows to hold, so it skips.
        _ => return,
    };
    let some_artifact = artifact().expect("PARG_ARTIFACT_DIR (or the sibling checkout) must carry the artifact");
    let mut seen = 0usize;
    for (index, row) in cases.iter().enumerate() {
        if row["kind"] != "accept" {
            continue;
        }
        let input = row["input"].as_str().unwrap();
        let bound = substrate::parse_bound(&some_artifact, input)
            .unwrap_or_else(|| panic!("accept {index} rejected: {input}"));
        if row.get("bound").is_some() {
            let want = &row["bound"];
            assert!(
                same(&bound, want),
                "bound drift at {index}: {input}\nwant {}\ngot  {}",
                brief(want),
                brief(&bound),
            );
        }
        seen += 1;
    }
    assert!(seen > 0, "the corpus carries accept rows");
}

#[test]
fn reject_rows_reject() {
    let cases = match corpus_cases() {
        Some(cases) if !cases.is_empty() => cases,
        _ => return,
    };
    let some_artifact = artifact().expect("PARG_ARTIFACT_DIR (or the sibling checkout) must carry the artifact");
    for (index, row) in cases.iter().enumerate() {
        if row["kind"] != "reject" {
            continue;
        }
        let input = row["input"].as_str().unwrap();
        assert!(
            substrate::parse_bound(&some_artifact, input).is_none(),
            "reject {index} accepted: {input}"
        );
    }
}

#[test]
fn declared_render_and_derive_reproduce_the_frozen_rows() {
    let cases = match corpus_cases() {
        Some(cases) if !cases.is_empty() => cases,
        _ => return,
    };
    let some_artifact = artifact().expect("PARG_ARTIFACT_DIR (or the sibling checkout) must carry the artifact");
    let mut seen = 0usize;
    for (index, row) in cases.iter().enumerate() {
        if row["kind"] == "reject" {
            continue;
        }
        let input = row["input"].as_str().unwrap();
        if let Some(rendered) = row.get("rendered").and_then(|r| r.as_object()) {
            for (face, expected) in rendered {
                let want = expected.as_str().unwrap();
                let out = some_artifact
                    .render_string(substrate::ENTRY, input, face)
                    .unwrap_or_else(|e| panic!("render {index} ({face}) failed: {input}: {e}"));
                assert!(
                    out == *want,
                    "render drift at {index} ({face}): {input}\nwant {want}\ngot  {out}",
                );
                seen += 1;
            }
        }
        if let Some(derived) = row.get("derived").and_then(|r| r.as_object()) {
            for (name, expected) in derived {
                let want = expected.as_str().unwrap();
                let out = some_artifact
                    .derive_string(substrate::ENTRY, input, name)
                    .unwrap_or_else(|e| panic!("derive {index} ({name}) failed: {input}: {e}"));
                assert!(
                    out == *want,
                    "derive drift at {index} ({name}): {input}\nwant {want}\ngot  {out}",
                );
                seen += 1;
            }
        }
    }
    assert!(seen > 0, "the corpus carries rendered/derived rows");
}
