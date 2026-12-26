use super::*;

#[test]
fn enabled_rule_object_is_valid_and_matches_public_schema() {
    let config = MarkdownLintConfig {
        raw: json!({
            "default": false,
            "MD007": { "enabled": true, "indent": 4 }
        }),
    };

    let validation_errors = config.validate_against_schema();
    assert!(
        validation_errors.is_empty(),
        "enabled object should validate: {validation_errors:?}"
    );

    let schema = MarkdownLintConfig::schema();
    let enabled = schema["properties"]["MD007"]["anyOf"][1]["properties"]["enabled"]
        .as_object()
        .expect("schema should expose the enabled property");
    assert_eq!(enabled["type"], "boolean");
    assert_eq!(enabled["description"], "Enable or disable MD007.");
    assert!(!enabled.contains_key("default"));

    let options = config.to_lint_options();
    assert!(options.rules["MD007"].enabled);
    assert_eq!(options.rules["MD007"].properties["indent"], "4");
    assert!(!options.rules["MD001"].enabled);
}

#[test]
fn invalid_enabled_type_is_rejected_and_default_false_stays_disabled() {
    let invalid = MarkdownLintConfig {
        raw: json!({ "default": false, "MD007": { "enabled": "yes" } }),
    };
    let errors = invalid.validate_against_schema();
    assert!(errors.iter().any(|error| {
        error.rule_id.as_deref() == Some("MD007")
            && error.property.as_deref() == Some("enabled")
            && matches!(
                error.kind,
                ConfigErrorKind::InvalidType {
                    actual: "string",
                    ..
                }
            )
    }));

    let config = MarkdownLintConfig {
        raw: json!({ "default": false, "MD007": { "indent": 4 } }),
    };
    assert!(config.validate_against_schema().is_empty());
    let options = config.to_lint_options();
    assert!(!options.rules["MD007"].enabled);

    let dir = TestDir::new("formatter");
    let file = dir.path().join("invalid-enabled.md");
    let config_path = dir.path().join("invalid.json");
    fs::write(&file, "- parent\n").unwrap();
    fs::write(
        &config_path,
        r#"{"default":false,"MD007":{"enabled":"yes"}}"#,
    )
    .unwrap();
    let result = run_kml(&[
        "fmt",
        "--output",
        "json",
        "--config",
        &path(&config_path),
        &path(&file),
    ]);
    assert_eq!(result.status.code(), Some(2));
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["errors"][0]["kind"], "config");
}
