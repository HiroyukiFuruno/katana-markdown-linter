use super::*;
use crate::config::MarkdownLintConfig;
use serde_json::json;

#[test]
fn lint_maps_configured_severity_variants() {
    let mut options = LintOptions::default();
    options.rules.insert(
        "MD001".to_string(),
        RuleConfig {
            enabled: true,
            ..RuleConfig::default()
        },
    );

    for severity in [Severity::Error, Severity::Info] {
        options.default_severity = severity;
        let results = MarkdownLinter::lint("# title\n\n### skipped heading", &options)
            .expect("lint should succeed");
        assert!(results
            .iter()
            .any(|result| { result.rule_id == "MD001" && result.severity == severity }));
    }

    options
        .rules
        .get_mut("MD001")
        .expect("MD001 config should exist")
        .enabled = false;
    let disabled_results = MarkdownLinter::lint("# title\n\n### skipped heading", &options)
        .expect("lint should succeed");
    assert!(!disabled_results
        .iter()
        .any(|result| result.rule_id == "MD001"));
}

mod catalog;

mod diagnostics;

mod styles;

mod fixes;
