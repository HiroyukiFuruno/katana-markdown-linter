use super::*;

#[test]
fn cli_fmt_file_batch_reports_fix_engine_errors_and_preserves_failed_file() {
    let dir = TestDir::new("formatter");
    let failed = dir.path().join("conflicting.md");
    let successful = dir.path().join("successful.md");
    let config = dir.path().join("conflicting.json");
    let original = "# Title\nParagraph\n";
    fs::write(&failed, original).expect("failed fixture should be written");
    fs::write(&successful, "# Ready\n").expect("successful fixture should be written");
    fs::write(
        &config,
        r#"{"default":true,"MD012":{"maximum":0},"MD022":true}"#,
    )
    .expect("contradictory config should be written");

    let result = run_kml(&[
        "fmt",
        "--output",
        "json",
        "--config",
        &path(&config),
        &path(&failed),
        &path(&successful),
    ]);
    assert_eq!(result.status.code(), Some(2));
    let report: serde_json::Value =
        serde_json::from_slice(&result.stdout).expect("fmt should report a structured JSON error");
    assert_eq!(report["errors"][0]["kind"], "rule");
    assert_eq!(report["errors"][0]["path"], path(&failed));
    assert_eq!(report["files"].as_array().unwrap().len(), 1);
    assert_eq!(report["files"][0]["path"], path(&successful));
    assert_eq!(fs::read_to_string(&failed).unwrap(), original);
    assert_eq!(fs::read_to_string(&successful).unwrap(), "# Ready\n");
}

#[test]
fn cli_fmt_stdin_reports_fix_engine_errors_as_json() {
    let dir = TestDir::new("formatter");
    let config = dir.path().join("conflicting.json");
    fs::write(
        &config,
        r#"{"default":true,"MD012":{"maximum":0},"MD022":true}"#,
    )
    .expect("contradictory config should be written");

    let result = run_kml_with_stdin(
        &[
            "fmt",
            "--stdin",
            "--output",
            "json",
            "--config",
            &path(&config),
        ],
        "# Title\nParagraph\n",
    );
    assert_eq!(result.status.code(), Some(2));
    let report: serde_json::Value =
        serde_json::from_slice(&result.stdout).expect("fmt should report a structured JSON error");
    assert_eq!(report["errors"][0]["kind"], "rule");
    assert_eq!(report["errors"][0]["path"], "<stdin>");
    assert!(report["files"].as_array().unwrap().is_empty());
}
