use super::*;

#[test]
fn check_json_does_not_mutate_file() {
    let dir = TestDir::new("check-json-no-write");
    let file = dir.path().join("bad.md");
    let config = dir.path().join(".markdownlint.json");
    fs::write(&file, "#Title\n").expect("fixture should be written");
    fs::write(&config, "{ \"default\": false, \"MD018\": true }\n")
        .expect("config should be written");

    let output = run_kml(
        [
            "check",
            "--output",
            "json",
            "--config",
            file_text(&config).as_str(),
            file_text(&file).as_str(),
        ],
        None,
    );

    assert!(!output.status.success());
    assert_eq!(
        fs::read_to_string(&file).expect("fixture should be readable"),
        "#Title\n"
    );
    let json = stdout_json(&output);
    assert_eq!(json["command"], "check");
    assert_eq!(json["files"][0]["changed"], false);
    assert_eq!(json["files"][0]["applied_fixes"], 0);
    assert_eq!(json["summary"]["total_issues"], 1);
}

#[test]
fn check_fix_json_keeps_check_command_identity() {
    let dir = TestDir::new("check-fix-json-command");
    let file = dir.path().join("bad.md");
    let config = dir.path().join(".markdownlint.json");
    fs::write(&file, "#Title\n").expect("fixture should be written");
    fs::write(&config, "{ \"default\": false, \"MD018\": true }\n")
        .expect("config should be written");

    let output = run_kml(
        [
            "check",
            "--fix",
            "--output",
            "json",
            "--config",
            file_text(&config).as_str(),
            file_text(&file).as_str(),
        ],
        None,
    );

    assert!(output.status.success());
    assert_eq!(
        fs::read_to_string(&file).expect("fixture should be readable"),
        "# Title\n"
    );
    let json = stdout_json(&output);
    assert_eq!(json["command"], "check");
    assert_eq!(json["files"][0]["changed"], true);
    assert_eq!(json["files"][0]["applied_fixes"], 1);
    assert_eq!(json["files"][0]["fix_details"][0]["rule_id"], "MD018");
    assert_eq!(json["files"][0]["fix_details"][0]["applied"], true);
    assert_eq!(json["summary"]["total_issues"], 0);
}

#[test]
fn fix_json_reports_remaining_unsafe_diagnostics_without_applying_them() {
    let dir = TestDir::new("fix-json-safe-only");
    let file = dir.path().join("bad.md");
    let config = dir.path().join(".markdownlint.json");
    fs::write(&file, "**Important**\n\nText\n").expect("fixture should be written");
    fs::write(&config, "{ \"default\": false, \"MD036\": true }\n")
        .expect("config should be written");

    let output = run_kml(
        [
            "fix",
            "--output",
            "json",
            "--config",
            file_text(&config).as_str(),
            file_text(&file).as_str(),
        ],
        None,
    );

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        fs::read_to_string(&file).expect("fixture should be readable"),
        "**Important**\n\nText\n"
    );
    let json = stdout_json(&output);
    assert_eq!(json["command"], "fix");
    assert_eq!(json["files"][0]["changed"], false);
    assert_eq!(
        json["files"][0]["diagnostics"][0]["fix"]["safety"],
        "unsafe"
    );
    assert_eq!(
        json["summary"]["unsafe_fix_status"],
        "unsafe_mode_not_enabled"
    );
}

#[test]
fn check_fix_unsafe_yes_applies_unsafe_fixes() {
    let dir = TestDir::new("check-fix-unsafe-yes");
    let file = dir.path().join("bad.md");
    let config = dir.path().join(".markdownlint.json");
    fs::write(&file, "**Important**\n\nText\n").expect("fixture should be written");
    fs::write(&config, "{ \"default\": false, \"MD036\": true }\n")
        .expect("config should be written");

    let output = run_kml(
        [
            "check",
            "--fix",
            "--unsafe",
            "--yes",
            "--output",
            "json",
            "--config",
            file_text(&config).as_str(),
            file_text(&file).as_str(),
        ],
        None,
    );

    assert!(
        output.status.success(),
        "check --fix --unsafe --yes should apply unsafe fixes\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(&file).expect("fixture should be readable"),
        "# Important\n\nText\n"
    );
    let json = stdout_json(&output);
    assert_eq!(json["command"], "check");
    assert_eq!(json["files"][0]["changed"], true);
    assert_eq!(json["files"][0]["applied_fixes"], 1);
    assert_eq!(json["files"][0]["fix_details"][0]["rule_id"], "MD036");
    assert_eq!(json["summary"]["total_issues"], 0);
}

#[test]
fn fmt_json_uses_formatter_contract_without_lint_fixing_heading_text() {
    let dir = TestDir::new("fmt-json-contract");
    let file = dir.path().join("bad.md");
    fs::write(&file, "#Title\r\nText\n\n\n").expect("fixture should be written");

    let output = run_kml(["fmt", "--output", "json", file_text(&file).as_str()], None);

    assert!(output.status.success());
    assert_eq!(
        fs::read_to_string(&file).expect("fixture should be readable"),
        "#Title\nText\n"
    );
    let json = stdout_json(&output);
    assert_eq!(json["command"], "fmt");
    assert_eq!(json["files"][0]["changed"], true);
    assert_eq!(json["files"][0]["diagnostics"].as_array().unwrap().len(), 0);
}
