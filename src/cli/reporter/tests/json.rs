use super::*;

#[test]
fn json_report_keeps_shape_and_adds_localized_message_metadata() {
    let report = diagnostic_report("README.md", true);

    let json = serde_json::to_value(LocalizedCliReport::from_report(&report, Locale::Ja))
        .expect("localized report should serialize");

    assert_eq!(
        json["files"][0]["diagnostics"][0]["message_id"],
        "rule.generic"
    );
    assert_eq!(
        json["files"][0]["diagnostics"][0]["message_params"]["rule_id"],
        "MD018"
    );
    assert!(json["files"][0]["diagnostics"][0]["message"]
        .as_str()
        .expect("message should be string")
        .contains("ATX 見出し"));
    assert_eq!(
        json["files"][0]["diagnostics"][0]["fix"]["safety"],
        "unsafe"
    );
    assert_eq!(json["summary"]["unsafe_fixable_issues"], 1);
    assert_eq!(
        json["summary"]["unsafe_fix_status"],
        "unsafe_mode_not_enabled"
    );
}

#[test]
fn json_report_localizes_config_errors_with_stable_metadata() {
    let report = CliReport {
        command: "check",
        summary: CliSummary::default(),
        files: Vec::new(),
        errors: vec![CliError::config(
            Path::new("<stdin>"),
            "config file not found: missing.json".to_string(),
        )],
    };

    let json = serde_json::to_value(LocalizedCliReport::from_report(&report, Locale::Ja))
        .expect("localized report should serialize");

    assert_eq!(json["errors"][0]["message_id"], "config.error");
    assert!(json["errors"][0]["message"]
        .as_str()
        .expect("message should be string")
        .contains("設定エラー"));
}

#[test]
fn json_report_localizes_structured_config_validation_errors() {
    let config = crate::MarkdownLintConfig {
        raw: serde_json::json!({ "MD999": true }),
    };
    let error = config
        .validate_cached_rules()
        .into_iter()
        .next()
        .expect("config should be invalid");
    let report = CliReport {
        command: "check",
        summary: CliSummary::default(),
        files: Vec::new(),
        errors: vec![CliError::config_validation(Path::new("README.md"), error)],
    };

    let json = serde_json::to_value(LocalizedCliReport::from_report(&report, Locale::Ja))
        .expect("localized report should serialize");

    assert_eq!(json["errors"][0]["message_id"], "config.unknown_rule");
    assert_eq!(json["errors"][0]["message_params"]["rule_id"], "MD999");
    assert_eq!(
        json["errors"][0]["message"],
        "未知の markdownlint rule です: MD999"
    );
}

#[test]
fn json_report_localizes_glob_errors_with_stable_metadata() {
    let report = CliReport {
        command: "check",
        summary: CliSummary::default(),
        files: Vec::new(),
        errors: vec![CliError::glob("invalid glob pattern".to_string())],
    };

    let json = serde_json::to_value(LocalizedCliReport::from_report(&report, Locale::Ja))
        .expect("localized report should serialize");

    assert_eq!(json["errors"][0]["kind"], "glob");
    assert_eq!(json["errors"][0]["message_id"], "glob.error");
    assert!(json["errors"][0]["message"]
        .as_str()
        .expect("message should be string")
        .contains("glob エラー"));
}
