use super::*;

#[test]
fn default_config_is_valid_json_object() {
    let config = MarkdownLintConfig::default();
    let root = config
        .raw
        .as_object()
        .expect("default config must be object");
    assert_eq!(root.get("default").and_then(Value::as_bool), Some(true));
}

#[test]
fn constructors_and_missing_file_load_return_default_config() {
    let missing_path = std::env::temp_dir().join(format!(
        "katana-markdown-linter-missing-{}.json",
        std::process::id()
    ));
    let _ = fs::remove_file(&missing_path);

    assert_eq!(MarkdownLintConfig::new().raw, json!({ "default": true }));
    assert_eq!(
        MarkdownLintConfig::create_default().raw,
        json!({ "default": true })
    );
    assert_eq!(
        MarkdownLintConfig::load(&missing_path)
            .expect("missing config should load default")
            .raw,
        json!({ "default": true })
    );
}

#[test]
fn validate_accepts_official_aliases_and_number_or_array_properties() {
    let config = MarkdownLintConfig {
        raw: json!({
            "default": false,
            "heading-increment": true,
            "first-line-h1": { "allow_preamble": true },
            "first-line-heading": false,
            "no-duplicate-heading": false,
            "no-inline-html": false,
            "MD022": {
                "lines_above": [1, 1, 1, 1, 1, 1],
                "lines_below": 1
            }
        }),
    };

    let rules = crate::rules::markdown::MarkdownLinterOps::get_user_configurable_rules();
    let errors = config.validate(&rules);
    assert_eq!(errors, Vec::new());

    assert_alias_options(&config.to_lint_options());
}

#[test]
fn to_lint_options_matches_markdownlint_config_semantics() {
    let config = MarkdownLintConfig {
        raw: json!({
            "default": false,
            "MD003": { "enabled": false, "style": "atx" },
            "MD007": { "enabled": true, "indent": 4, "start_indented": false },
            "MD013": true,
            "MD033": { "enabled": true, "allowed_elements": ["br"] }
        }),
    };

    let options = config.to_lint_options();

    assert_eq!(
        options.rules.get("MD001").map(|rule| rule.enabled),
        Some(false)
    );
    assert_eq!(
        options.rules.get("MD013").map(|rule| rule.enabled),
        Some(true)
    );

    assert_configured_properties(&options);
}
