use super::*;

#[test]
fn config_schema_outputs_json_schema_for_editor_completion() {
    let output = run_kml(["config", "schema", "--output", "json"], None);

    assert!(output.status.success());
    let json = stdout_json(&output);
    assert_eq!(
        json["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert_eq!(
        json["$id"],
        "https://schemas.katana.tools/kml/markdownlint.schema.json"
    );
    assert_eq!(json["type"], "object");
    assert_eq!(json["additionalProperties"], false);
    assert_eq!(json["properties"]["default"]["type"], "boolean");
    assert_eq!(json["properties"]["MD003"]["anyOf"][0]["type"], "boolean");
    let style_options = json["properties"]["MD003"]["anyOf"][1]["properties"]["style"]["enum"]
        .as_array()
        .expect("style enum should be an array");
    assert!(style_options.contains(&Value::String("atx".to_string())));
}

#[test]
fn check_accepts_official_alias_config_without_config_errors() {
    let dir = TestDir::new("official-alias-config");
    let file = dir.path().join("ok.md");
    let config = dir.path().join(".markdownlint.json");
    fs::write(&file, "# Title\n\nText\n").expect("fixture should be written");
    fs::write(
        &config,
        r#"{
  "default": false,
  "first-line-h1": { "allow_preamble": true },
  "first-line-heading": false,
  "no-duplicate-heading": false,
  "no-inline-html": false,
  "MD022": {
    "lines_above": [1, 1, 1, 1, 1, 1],
    "lines_below": 1
  }
}"#,
    )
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

    assert!(
        output.status.success(),
        "official alias config should not produce config errors\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(stdout_json(&output)["summary"]["total_issues"], 0);
}

#[test]
fn invalid_config_stops_before_linting_and_guides_override() {
    let dir = TestDir::new("invalid-config-stops");
    let file = dir.path().join("bad.md");
    let config = dir.path().join(".markdownlint.json");
    fs::write(&file, "#Title\n").expect("fixture should be written");
    fs::write(
        &config,
        r#"{ "default": false, "MD018": true, "MD003": { "style": "invalid" } }"#,
    )
    .expect("config should be written");

    let output = run_kml(
        [
            "check",
            "--config",
            file_text(&config).as_str(),
            file_text(&file).as_str(),
        ],
        None,
    );

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_contains(&stderr, "config error:");
    assert_contains(&stderr, "--ignore-config-errors");
    assert!(
        !stderr.contains("MD018"),
        "lint diagnostics should not be emitted when config is invalid\nstderr:\n{stderr}"
    );
}

#[test]
fn ignore_config_errors_continues_with_invalid_entries_ignored() {
    let dir = TestDir::new("ignore-config-errors");
    let file = dir.path().join("bad.md");
    let config = dir.path().join(".markdownlint.json");
    fs::write(&file, "#Title\n").expect("fixture should be written");
    fs::write(
        &config,
        r#"{ "default": false, "MD018": true, "MD003": { "style": "invalid" } }"#,
    )
    .expect("config should be written");

    let output = run_kml(
        [
            "check",
            "--ignore-config-errors",
            "--output",
            "json",
            "--config",
            file_text(&config).as_str(),
            file_text(&file).as_str(),
        ],
        None,
    );

    assert_eq!(output.status.code(), Some(1));
    let json = stdout_json(&output);
    assert_eq!(json["errors"][0]["kind"], "config");
    assert_eq!(json["files"][0]["diagnostics"][0]["rule_id"], "MD018");
}

#[test]
fn config_validation_reports_schema_property_errors() {
    let dir = TestDir::new("config-schema-validation");
    let file = dir.path().join("bad.md");
    let config = dir.path().join(".markdownlint.json");
    fs::write(&file, "# Title\n").expect("fixture should be written");
    fs::write(
        &config,
        r#"{ "default": true, "MD003": { "style": "invalid" } }"#,
    )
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

    assert_eq!(output.status.code(), Some(2));
    let json = stdout_json(&output);
    assert_eq!(json["errors"][0]["kind"], "config");
    assert_eq!(json["errors"][0]["message_id"], "config.invalid_enum_value");
    assert!(json["errors"][0]["message"]
        .as_str()
        .expect("message should be text")
        .contains("MD003.style"));
}

#[test]
fn config_get_rejects_an_explicit_missing_path() {
    let dir = TestDir::new("config-get");
    let defaults = run_kml_in(["config", "get"], None, dir.path());
    assert!(defaults.status.success(), "{defaults:?}");
    let missing = run_kml_in(
        ["config", "get", "--config", "missing.json"],
        None,
        dir.path(),
    );
    assert!(!missing.status.success(), "{missing:?}");
    assert!(missing.stdout.is_empty(), "{missing:?}");
    assert!(String::from_utf8_lossy(&missing.stderr).contains("missing.json"));
}
