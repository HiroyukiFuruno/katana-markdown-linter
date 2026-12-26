mod jsonc;

use super::*;
use serde_json::{json, Value};
use std::fs;

fn assert_alias_options(options: &crate::LintOptions) {
    assert_eq!(
        options.rules.get("MD001").map(|rule| rule.enabled),
        Some(true)
    );
    assert_eq!(
        options
            .rules
            .get("MD041")
            .and_then(|rule| rule.properties.get("allow_preamble")),
        Some(&"true".to_string())
    );
    assert_eq!(
        options.rules.get("MD024").map(|rule| rule.enabled),
        Some(false)
    );
    assert_eq!(
        options.rules.get("MD033").map(|rule| rule.enabled),
        Some(false)
    );
}

fn assert_invalid_root(rules: &[Box<dyn crate::rules::markdown::MarkdownRule>]) {
    let invalid_root = MarkdownLintConfig { raw: json!(true) };
    let root_errors = invalid_root.validate(rules);
    assert_eq!(root_errors.len(), 1);
    assert_eq!(
        root_errors[0].to_string(),
        "config root must be a JSON object"
    );
}

fn assert_rule_errors(errors: &[ConfigError]) {
    assert!(errors.iter().any(|error| {
        error.rule_id.as_deref() == Some("default")
            && matches!(
                error.kind,
                ConfigErrorKind::InvalidType {
                    actual: "string",
                    ..
                }
            )
    }));
    assert!(errors.iter().any(|error| {
        error.rule_id.as_deref() == Some("MD001")
            && error.property.as_deref() == Some("unknown")
            && matches!(error.kind, ConfigErrorKind::UnknownProperty)
            && error.to_string() == "MD001.unknown: unknown rule property"
    }));
    assert!(errors.iter().any(|error| {
        error.rule_id.as_deref() == Some("MD003")
            && matches!(error.kind, ConfigErrorKind::InvalidEnumValue { .. })
    }));
}

fn assert_type_errors(errors: &[ConfigError]) {
    assert!(errors.iter().any(|error| {
        error.rule_id.as_deref() == Some("MD013")
            && error.property.is_none()
            && matches!(
                error.kind,
                ConfigErrorKind::InvalidType {
                    actual: "number",
                    ..
                }
            )
            && error.to_string() == "MD013: rule config must be a boolean or object"
    }));
    assert!(errors.iter().any(|error| {
        error.rule_id.as_deref() == Some("MD033")
            && error.property.as_deref() == Some("table_allowed_elements")
            && matches!(
                error.kind,
                ConfigErrorKind::InvalidType {
                    actual: "array",
                    ..
                }
            )
    }));
}

fn assert_nullable_errors(errors: &[ConfigError]) {
    assert!(!errors.iter().any(|error| {
        error.rule_id.as_deref() == Some("MD043") && error.property.as_deref() == Some("headings")
    }));
    assert!(errors.iter().any(|error| {
        error.rule_id.as_deref() == Some("MD043")
            && error.property.as_deref() == Some("match_case")
            && matches!(
                error.kind,
                ConfigErrorKind::InvalidType { actual: "null", .. }
            )
    }));
    assert!(errors.iter().any(|error| {
        error.rule_id.as_deref() == Some("MD051")
            && error.property.as_deref() == Some("ignored_pattern")
            && matches!(
                error.kind,
                ConfigErrorKind::InvalidType {
                    actual: "number",
                    ..
                }
            )
    }));
}

fn assert_configured_properties(options: &crate::LintOptions) {
    let md003 = options.rules.get("MD003").expect("MD003 should exist");
    assert!(!md003.enabled);
    assert_eq!(md003.properties.get("style"), Some(&"atx".to_string()));

    let md007 = options.rules.get("MD007").expect("MD007 should exist");
    assert!(md007.enabled);
    assert_eq!(md007.properties.get("indent"), Some(&"4".to_string()));
    assert_eq!(
        md007.properties.get("start_indented"),
        Some(&"false".to_string())
    );
    assert!(!md007.properties.contains_key("enabled"));

    let md033 = options.rules.get("MD033").expect("MD033 should exist");
    assert_eq!(
        md033.properties.get("allowed_elements"),
        Some(&"[\"br\"]".to_string())
    );
}

mod resolution;

mod schema;
