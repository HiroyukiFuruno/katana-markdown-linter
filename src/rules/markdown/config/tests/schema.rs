use super::*;

#[test]
fn validate_reports_unknown_rules_and_type_mismatches() {
    let mut config = MarkdownLintConfig::default();
    config.set_rule_enabled("MD999", true);
    config.set_rule_property("MD001", "front_matter_title", Value::Number(1.into()));

    let rules = crate::rules::markdown::MarkdownLinterOps::get_user_configurable_rules();
    let errors = config.validate(&rules);

    assert!(errors.iter().any(|error| {
        error.rule_id.as_deref() == Some("MD999")
            && matches!(error.kind, ConfigErrorKind::UnknownRule)
    }));
    let unknown = errors
        .iter()
        .find(|error| matches!(error.kind, ConfigErrorKind::UnknownRule))
        .expect("unknown rule error should exist");
    assert_eq!(unknown.kind_code(), "unknown_rule");
    assert_eq!(unknown.message_id(), "config.unknown_rule");
    assert_eq!(
        unknown.localized_message(crate::i18n::Locale::Ja),
        "未知の markdownlint rule です: MD999"
    );
    assert!(errors.iter().any(|error| {
        error.rule_id.as_deref() == Some("MD001")
            && error.property.as_deref() == Some("front_matter_title")
            && matches!(error.kind, ConfigErrorKind::InvalidType { .. })
    }));
}

#[test]
fn validate_covers_root_rule_property_and_enum_errors() {
    let rules = crate::rules::markdown::MarkdownLinterOps::get_user_configurable_rules();

    assert_invalid_root(&rules);

    let config = MarkdownLintConfig {
        raw: json!({
            "default": "true",
            "MD001": {
                "front_matter_title": "^title$",
                "unknown": true
            },
            "MD003": { "style": "invalid" },
            "MD004": { "style": "dash" },
            "MD007": { "indent": 2, "start_indented": false },
            "MD013": 80,
            "MD033": {
                "allowed_elements": ["br"],
                "table_allowed_elements": [1]
            },
            "MD043": { "headings": null, "match_case": null },
            "MD051": { "ignore_case": true, "ignored_pattern": 1 }
        }),
    };

    let errors = config.validate(&rules);
    assert_rule_errors(&errors);
    assert_type_errors(&errors);
    assert_nullable_errors(&errors);
}

#[test]
fn nullable_headings_does_not_allow_null_for_other_array_properties() {
    let rules = crate::rules::markdown::MarkdownLinterOps::get_user_configurable_rules();
    let config = MarkdownLintConfig {
        raw: json!({ "MD033": { "table_allowed_elements": null } }),
    };
    assert!(config.validate(&rules).iter().any(|error| {
        error.rule_id.as_deref() == Some("MD033")
            && error.property.as_deref() == Some("table_allowed_elements")
            && matches!(
                error.kind,
                ConfigErrorKind::InvalidType { actual: "null", .. }
            )
    }));
}
