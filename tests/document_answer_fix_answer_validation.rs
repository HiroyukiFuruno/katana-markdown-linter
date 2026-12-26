use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
#[path = "support/workspace.rs"]
mod workspace;
use workspace::TestDir;

struct DocumentAnswerCase {
    root: PathBuf,
    dir: TestDir,
}

impl DocumentAnswerCase {
    fn new(name: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let dir = TestDir::new(name);
        Self { root, dir }
    }

    fn write_sample(&self, input: &str, answer: &str) {
        fs::write(self.input(), input).expect("input fixture should be written");
        fs::write(self.answer(), answer).expect("answer fixture should be written");
    }

    fn write_config(&self, content: &str) {
        fs::write(self.config(), content).expect("config should be written");
    }

    fn write_manifest(&self, rule_id: &str) {
        write_json(
            &self.manifest(),
            &json!({
                "schema_version": 1,
                "license_allowlist": ["MIT"],
                "samples": [
                    {
                        "id": "mini-public-answer-validation",
                        "kind": "public",
                        "input_path": self.input().display().to_string(),
                        "answer_path": self.answer().display().to_string(),
                        "source_repository": "HiroyukiFuruno/katana-markdown-linter",
                        "source_commit": "d57b33878aae976677e361a0c1cae2e9f6463d4e",
                        "source_path": "mini/sample.md",
                        "license": "MIT",
                        "retrieved_at": "2026-04-29",
                        "selection_reason": "Minimal answer validation fixture.",
                        "historical_patterns": [rule_id],
                        "answer_reviewed": true,
                        "answer_review_note": "Expected Markdown output was reviewed independently."
                    }
                ]
            }),
        );
    }

    fn run(&self) -> std::process::Output {
        Command::new("python3")
            .arg(self.root.join("scripts/ci/document-answer-fix.py"))
            .arg("--manifest")
            .arg(self.manifest())
            .arg("--config")
            .arg(self.config())
            .arg("--report")
            .arg(self.report_path())
            .arg("--minimum-public")
            .arg("1")
            .arg("--minimum-original")
            .arg("0")
            .arg("--")
            .arg(env!("CARGO_BIN_EXE_kml"))
            .output()
            .expect("document answer runner should start")
    }

    fn report(&self) -> Value {
        read_json(&self.report_path())
    }

    fn input(&self) -> PathBuf {
        self.dir.path().join("sample.md")
    }

    fn answer(&self) -> PathBuf {
        self.dir.path().join("sample_answer.md")
    }

    fn config(&self) -> PathBuf {
        self.dir.path().join(".markdownlint.json")
    }

    fn manifest(&self) -> PathBuf {
        self.dir.path().join("manifest.json")
    }

    fn report_path(&self) -> PathBuf {
        self.dir.path().join("report.json")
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

#[path = "document_answer_fix_answer_validation/validation.rs"]
mod validation;
