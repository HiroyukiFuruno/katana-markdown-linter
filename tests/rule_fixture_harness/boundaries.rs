use super::*;

#[test]
fn config_alias_and_lifecycle_behavior_is_fixed() {
    let rules = MarkdownLinterOps::get_user_configurable_rules();
    let alias_config = MarkdownLintConfig {
        raw: serde_json::json!({ "heading-increment": true }),
    };
    let alias_errors = alias_config.validate(&rules);
    assert!(alias_errors.is_empty());

    let unknown_config = MarkdownLintConfig {
        raw: serde_json::json!({ "not-a-real-rule": true }),
    };
    let unknown_errors = unknown_config.validate(&rules);
    assert!(unknown_errors
        .iter()
        .any(|error| matches!(error.kind, ConfigErrorKind::UnknownRule)));

    let catalog = katana_markdown_linter::RuleCatalogService::rule_catalog();
    assert!(catalog.deprecated.is_empty());
    assert!(catalog.removed.is_empty());
}

#[test]
fn config_property_error_shapes_are_fixed() {
    let rules = MarkdownLinterOps::get_user_configurable_rules();
    let cases = [
        (
            serde_json::json!({ "MD060": { "unknown": true } }),
            "unknown property",
        ),
        (
            serde_json::json!({ "MD060": { "aligned_delimiter": null } }),
            "wrong type",
        ),
        (
            serde_json::json!({ "MD060": { "style": "invalid" } }),
            "invalid enum",
        ),
    ];

    for (raw, label) in cases {
        let errors = MarkdownLintConfig { raw }.validate(&rules);
        assert!(!errors.is_empty(), "{label} should be invalid");
    }
}

#[test]
fn edge_cases_cover_empty_no_newline_long_code_fence_and_html() {
    let options = LintOptions::default();
    let empty = MarkdownLinter::lint("", &options).expect("lint should run");
    assert!(empty.iter().all(|diagnostic| diagnostic.rule_id != "MD043"));

    let missing_newline = MarkdownLinter::lint("text", &options).expect("lint should run");
    assert!(missing_newline
        .iter()
        .any(|diagnostic| diagnostic.rule_id == "MD047"));

    let long_line = format!("{} b c\n", "a".repeat(78));
    let long_line_diagnostics =
        MarkdownLinter::lint(&long_line, &options).expect("lint should run");
    assert!(long_line_diagnostics
        .iter()
        .any(|diagnostic| diagnostic.rule_id == "MD013"));

    let fenced_heading = MarkdownLinter::lint("# Title\n\n```\n### skipped\n```\n", &options)
        .expect("lint should run");
    assert!(fenced_heading
        .iter()
        .all(|diagnostic| diagnostic.rule_id != "MD001"));

    let html = MarkdownLinter::lint("<span>text</span>\n", &options).expect("lint should run");
    assert!(html.iter().any(|diagnostic| diagnostic.rule_id == "MD033"));
}

#[test]
fn edge_cases_cover_list_heading_and_table_boundaries() {
    let options = LintOptions::default();
    let list =
        MarkdownLinter::lint("- one\n  - nested\n   - off\n", &options).expect("lint should run");
    assert!(list.iter().any(|diagnostic| diagnostic.rule_id == "MD005"));
    assert!(list.iter().any(|diagnostic| diagnostic.rule_id == "MD007"));

    let heading = MarkdownLinter::lint("# H1\n\n### H3\n", &options).expect("lint should run");
    assert!(heading
        .iter()
        .any(|diagnostic| diagnostic.rule_id == "MD001"));

    let table = MarkdownLinter::lint("| a | b |\n|---|---|\n| 1 | 2 | 3 |\n", &options)
        .expect("lint should run");
    assert!(table.iter().any(|diagnostic| diagnostic.rule_id == "MD056"));
}

#[test]
fn front_matter_and_gfm_extension_behavior_is_explicit() {
    let options = LintOptions::default();
    let front_matter = "---\ntitle: Doc\n---\n\n# Doc\n";
    let diagnostics = MarkdownLinter::lint(front_matter, &options).expect("lint should run");
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.rule_id == "MD041"),
        "front matter is currently parsed as markdown content, not skipped for first-line heading"
    );

    let gfm_table = "|a| b |\n|---|---|\n| c | d |\n";
    let table_diagnostics = MarkdownLinter::lint(gfm_table, &options).expect("lint should run");
    assert!(table_diagnostics
        .iter()
        .any(|diagnostic| diagnostic.rule_id == "MD060"));
}

#[test]
fn cli_reference_edge_cases_are_represented_without_copying_implementations() {
    let matrix = matrix();
    let matrix_rule_ids = rules(&matrix).iter().map(rule_id).collect::<BTreeSet<_>>();

    for rule_id in ["MD013", "MD033", "MD047", "MD056", "MD060"] {
        assert!(
            matrix_rule_ids.contains(rule_id),
            "{rule_id} is kept as a CLI-parity edge case inspired by rumdl/mado behavior"
        );
    }
}
