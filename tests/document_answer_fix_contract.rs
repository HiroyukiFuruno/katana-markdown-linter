use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
#[path = "support/workspace.rs"]
mod workspace;
use workspace::TestDir;

fn commonmark_events(source: &str) -> Vec<String> {
    pulldown_cmark::Parser::new(source)
        .map(|event| format!("{event:?}"))
        .collect()
}

fn assert_manifest_sample(root: &Path, sample: &Value) {
    let id = non_empty(sample, "id");
    let kind = non_empty(sample, "kind");
    let input = sample_path(root, sample, "input_path");
    let answer = sample_path(root, sample, "answer_path");
    let answer_name = answer
        .file_name()
        .and_then(|it| it.to_str())
        .expect("answer path should have a UTF-8 file name");

    assert!(input.is_file(), "{id}: input file is missing");
    assert!(answer.is_file(), "{id}: answer file is missing");
    assert!(
        answer_name.ends_with("_answer.md"),
        "{id}: answer fixture should use xxx_answer.md naming"
    );
    assert!(non_empty(sample, "source_repository").contains('/'));
    assert_eq!(non_empty(sample, "source_commit").len(), 40);
    assert!(non_empty(sample, "source_path").ends_with(".md"));
    assert_eq!(non_empty(sample, "license"), "MIT");
    assert!(!non_empty(sample, "retrieved_at").is_empty());
    assert!(!non_empty(sample, "selection_reason").is_empty());
    assert_eq!(
        sample["answer_reviewed"], true,
        "{id}: answer review missing"
    );
    assert!(!non_empty(sample, "answer_review_note").is_empty());

    if kind == "original" {
        let content = fs::read_to_string(input).expect("original input should be readable");
        assert!(
            content.chars().count() >= 200,
            "{id}: original sample should contain at least 200 characters"
        );
        let patterns = sample["historical_patterns"]
            .as_array()
            .expect("historical_patterns should be an array");
        assert!(
            patterns.len() >= 2,
            "{id}: original sample should combine at least two historical patterns"
        );
    }
}

fn count_kind(samples: &[Value], kind: &str) -> usize {
    samples
        .iter()
        .filter(|sample| sample["kind"].as_str() == Some(kind))
        .count()
}

fn non_empty<'a>(sample: &'a Value, key: &str) -> &'a str {
    let value = sample[key]
        .as_str()
        .unwrap_or_else(|| panic!("sample field `{key}` should be a string"));
    assert!(!value.trim().is_empty(), "sample field `{key}` is empty");
    value
}

fn sample_path(root: &Path, sample: &Value, key: &str) -> PathBuf {
    let path = PathBuf::from(non_empty(sample, key));
    if path.is_absolute() {
        path
    } else {
        root.join(path)
    }
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).expect("JSON file should be readable"))
        .expect("JSON file should parse")
}

fn write_json(path: &Path, value: &Value) {
    fs::write(
        path,
        serde_json::to_string_pretty(value).expect("JSON should serialize"),
    )
    .expect("JSON file should be written");
}

fn mini_sample(id: &str, input: &Path, answer: &Path) -> Value {
    json!({
        "id": id,
        "kind": "public",
        "input_path": input.display().to_string(),
        "answer_path": answer.display().to_string(),
        "source_repository": "HiroyukiFuruno/katana-markdown-linter",
        "source_commit": "d57b33878aae976677e361a0c1cae2e9f6463d4e",
        "source_path": format!("mini/{id}.md"),
        "license": "MIT",
        "retrieved_at": "2026-04-29",
        "selection_reason": "Minimal manifest identity contract fixture.",
        "historical_patterns": ["identity"],
        "answer_reviewed": true,
        "answer_review_note": "Minimal contract fixture."
    })
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[path = "document_answer_fix_contract/answers.rs"]
mod answers;

#[path = "document_answer_fix_contract/metadata.rs"]
mod metadata;

#[path = "document_answer_fix_contract/execution.rs"]
mod execution;
