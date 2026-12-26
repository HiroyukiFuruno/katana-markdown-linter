use super::*;

#[test]
fn fixture_matrix_reports_missing_stale_and_manual_required_items() {
    let catalog = UpstreamCatalog {
        source: "test".to_string(),
        rules: vec![UpstreamDocumentService::parse_rule_document(
            r#"# `MD001` - Heading increment

Tags: `headings`

Aliases: `heading-increment`
"#,
        )
        .expect("document should parse")],
    };
    let matrix = stale_fixture_matrix();

    let drift = compare::compare_fixture_matrix(&catalog, &matrix);

    assert_eq!(drift.summary.missing_fixtures, 1);
    assert_eq!(drift.summary.stale_fixtures, 1);
    assert_eq!(drift.summary.manual_required, 1);
    assert!(drift
        .items
        .iter()
        .any(|item| item.drift_type == RuleFixtureDriftType::MissingFixture));
    assert!(drift
        .items
        .iter()
        .any(|item| item.drift_type == RuleFixtureDriftType::StaleFixture));
}

#[test]
fn renders_and_writes_fixture_matrix_reports() {
    let catalog = UpstreamCatalog {
        source: "test".to_string(),
        rules: vec![UpstreamDocumentService::parse_rule_document(
            r#"# `MD999` - Example rule

Tags: `test`

Aliases: `example-rule`

```markdown
bad
```
"#,
        )
        .expect("document should parse")],
    };
    let matrix = build::build_fixture_matrix(&catalog);
    let markdown = report::render_fixture_matrix_summary(&matrix);
    assert_eq!(markdown, concat!(
        "# Rule Fixture Matrix\n\n",
        "- total rules: 1\n- rules with examples: 1\n- rules with fix metadata: 0\n",
        "- rules with parameters: 0\n- manual required: 1\n\n",
        "- missing fixtures: 0\n- stale fixtures: 0\n\n",
        "| Rule | Aliases | Parameters | Examples | Fixable | Manual Required |\n",
        "| --- | --- | ---: | ---: | --- | --- |\n",
        "| MD999 | example-rule | 0 | 1 | unknown | config fixture has no documented parameters |\n",
    ));
    assert_fixture_files_written(&matrix);
}
