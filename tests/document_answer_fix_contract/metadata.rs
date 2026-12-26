use super::*;

#[test]
fn duplicate_manifest_ids_fail_in_metadata_validation() {
    let root = workspace_root();
    let workspace = TestDir::new("document-answer-duplicate-id");
    let dir = workspace.path();
    let input_a = dir.join("a.md");
    let input_b = dir.join("b.md");
    let answer_a = dir.join("a_answer.md");
    let answer_b = dir.join("b_answer.md");
    let manifest = dir.join("manifest.json");
    let config = dir.join(".markdownlint.json");
    let report = dir.join("report.json");

    fs::write(&input_a, "# A\n").expect("first input should be written");
    fs::write(&input_b, "# B\n").expect("second input should be written");
    fs::write(&answer_a, "# A\n").expect("first answer should be written");
    fs::write(&answer_b, "# B\n").expect("second answer should be written");
    fs::write(&config, "{\"default\":false}\n").expect("config should be written");
    let mut first = mini_sample("duplicate-sample", &input_a, &answer_a);
    let mut second = mini_sample("duplicate-sample", &input_b, &answer_b);
    first["source_path"] = json!("mini/a.md");
    second["source_path"] = json!("mini/b.md");
    write_json(
        &manifest,
        &json!({
            "schema_version": 1,
            "license_allowlist": ["MIT"],
            "samples": [first, second]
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
        !output.status.success(),
        "duplicate IDs must fail validation"
    );
    let evidence = read_json(&report);
    assert_eq!(evidence["summary"]["metadata_errors"], 1);
    assert!(evidence["summary"]["fix_pass_exit_codes"].is_null());
    assert!(evidence["samples"].is_null());
    assert!(
        evidence["release_blocking_issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue.as_str().unwrap().contains("duplicate sample id")),
        "metadata report should explain duplicate identity"
    );
}

#[test]
fn unsafe_ids_and_ambiguous_paths_fail_in_metadata_validation() {
    let root = workspace_root();
    let workspace = TestDir::new("document-answer-invalid-mapping");
    let dir = workspace.path();
    let input_a = dir.join("a.md");
    let input_b = dir.join("b.md");
    let answer_a = dir.join("a_answer.md");
    let answer_b = dir.join("b_answer.md");
    let config = dir.join(".markdownlint.json");
    fs::write(&input_a, "# A\n").expect("first input should be written");
    fs::write(&input_b, "# B\n").expect("second input should be written");
    fs::write(&answer_a, "# A\n").expect("first answer should be written");
    fs::write(&answer_b, "# B\n").expect("second answer should be written");
    fs::write(&config, "{\"default\":false}\n").expect("config should be written");

    let invalid_cases = [
        (
            "unsafe-id",
            vec![mini_sample("../escape", &input_a, &answer_a)],
            "safe filename component",
        ),
        (
            "duplicate-input",
            vec![
                mini_sample("sample-a", &input_a, &answer_a),
                mini_sample("sample-b", &input_a, &answer_b),
            ],
            "input path is also used",
        ),
        (
            "cross-role-path",
            vec![
                mini_sample("sample-a", &input_a, &input_b),
                mini_sample("sample-b", &input_b, &answer_b),
            ],
            "input path is also an answer path",
        ),
    ];

    for (case_id, samples, expected_error) in invalid_cases {
        let manifest = dir.join(format!("{case_id}.json"));
        let report = dir.join(format!("{case_id}-report.json"));
        write_json(
            &manifest,
            &json!({
                "schema_version": 1,
                "license_allowlist": ["MIT"],
                "samples": samples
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
        assert!(!output.status.success(), "{case_id} must fail validation");
        let evidence = read_json(&report);
        assert!(evidence["summary"]["metadata_errors"].as_u64().unwrap() > 0);
        assert!(evidence["summary"]["fix_pass_exit_codes"].is_null());
        assert!(
            evidence["release_blocking_issues"]
                .as_array()
                .unwrap()
                .iter()
                .any(|issue| issue.as_str().unwrap().contains(expected_error)),
            "{case_id} report should explain invalid identity mapping"
        );
    }
}
