use super::*;

#[test]
fn document_answer_manifest_records_public_and_original_samples() {
    let root = workspace_root();
    let manifest_path = root.join("tests/fixtures/document-answer-fix/manifest.json");
    let manifest = read_json(&manifest_path);
    let samples = manifest["samples"]
        .as_array()
        .expect("manifest samples should be an array");
    let public_count = count_kind(samples, "public");
    let original_count = count_kind(samples, "original");

    assert!(
        public_count >= 200,
        "public corpus should contain at least 200 samples"
    );
    assert!(
        original_count >= 72,
        "original corpus should retain 70 existing samples and two HTML boundary samples"
    );

    for sample in samples {
        assert_manifest_sample(&root, sample);
    }
    let mutations = samples
        .iter()
        .filter(|sample| sample.get("mutation").and_then(Value::as_str).is_some())
        .collect::<Vec<_>>();
    assert!(
        mutations.len() >= 6,
        "at least six intentional mutation fixtures are required"
    );
    for sample in mutations {
        let id = non_empty(sample, "id");
        let input = fs::read(sample_path(&root, sample, "input_path"))
            .expect("mutated input should be readable");
        let answer = fs::read(sample_path(&root, sample, "answer_path"))
            .expect("mutated answer should be readable");
        let input_text = String::from_utf8(input.clone()).expect("mutated input should be UTF-8");
        let answer_text =
            String::from_utf8(answer.clone()).expect("mutated answer should be UTF-8");
        assert_ne!(
            input, answer,
            "{id}: mutation must have an independent answer"
        );
        assert!(
            input_text.chars().count() >= 200,
            "{id}: mutated input should contain at least 200 characters"
        );
        let changed_lines = input_text
            .lines()
            .zip(answer_text.lines())
            .filter(|(before, after)| before != after)
            .count()
            + input_text
                .lines()
                .count()
                .abs_diff(answer_text.lines().count());
        assert!(
            (1..=3).contains(&changed_lines),
            "{id}: expected one to three independently authored line changes, saw {changed_lines}"
        );
        assert!(!non_empty(sample, "mutation").is_empty());
    }
}

#[test]
fn document_answer_runner_compares_fixed_output_with_answer_fixture() {
    let root = workspace_root();
    let workspace = TestDir::new("document-answer-fix-runner");
    let dir = workspace.path();
    let input = dir.join("sample.md");
    let answer = dir.join("sample_answer.md");
    let manifest = dir.join("manifest.json");
    let config = dir.join(".markdownlint.json");
    let report = dir.join("report.json");

    fs::write(&input, "#Title\n").expect("input fixture should be written");
    fs::write(&answer, "# Title\n").expect("answer fixture should be written");
    fs::write(&config, "{ \"default\": false, \"MD018\": true }\n")
        .expect("config should be written");
    write_json(
        &manifest,
        &json!({
            "schema_version": 1,
            "license_allowlist": ["MIT"],
            "samples": [
                {
                    "id": "mini-public-md018",
                    "kind": "public",
                    "input_path": input.display().to_string(),
                    "answer_path": answer.display().to_string(),
                    "source_repository": "HiroyukiFuruno/katana-markdown-linter",
                    "source_commit": "d57b33878aae976677e361a0c1cae2e9f6463d4e",
                    "source_path": "mini/sample.md",
                    "license": "MIT",
                    "retrieved_at": "2026-04-29",
                    "selection_reason": "Minimal runner contract fixture.",
                    "historical_patterns": ["MD018"],
                    "answer_reviewed": true,
                    "answer_review_note": "Expected heading spacing was reviewed manually."
                }
            ]
        }),
    );

    let output = Command::new("python3")
        .arg(root.join("scripts/ci/document-answer-fix.py"))
        .arg("--manifest")
        .arg(&manifest)
        .arg("--config")
        .arg(&config)
        .arg("--report")
        .arg(&report)
        .arg("--minimum-public")
        .arg("1")
        .arg("--minimum-original")
        .arg("0")
        .arg("--")
        .arg(env!("CARGO_BIN_EXE_kml"))
        .output()
        .expect("document answer runner should start");

    assert!(
        output.status.success(),
        "runner failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let evidence = read_json(&report);
    assert_eq!(evidence["summary"]["mismatches"], 0);
    assert_eq!(evidence["summary"]["fix_pass_exit_codes"], json!([0, 0, 0]));
    assert_eq!(evidence["summary"]["safe_fixable_remaining"], 0);
    assert_eq!(evidence["summary"]["answer_safe_fixable_remaining"], 0);
    assert_eq!(
        evidence["release_blocking_issues"]
            .as_array()
            .expect("release blockers should be an array")
            .len(),
        0
    );
}

#[test]
fn document_answer_fix_pass_evaluator_catches_non_idempotent_bytes() {
    let root = workspace_root();
    let output = Command::new("python3")
        .arg("-c")
        .arg(
            "import sys; sys.path.insert(0, sys.argv[1]); from document_answer_fix_runner import evaluate_fix_passes; expected=b'answer\\n'; issues=evaluate_fix_passes(expected, [expected, b'answer \\n', expected]); assert any('fix pass 2 changed output' in issue for issue in issues), issues",
        )
        .arg(root.join("scripts/ci"))
        .output()
        .expect("fix pass evaluator should start");

    assert!(
        output.status.success(),
        "evaluator should reject a binary change between fix passes\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
