use super::*;

#[test]
fn fix_keeps_unmodified_content_when_no_fixes_apply() {
    let content = "# title\n\nParagraph\n";
    let options = LintOptions::default();
    let result = MarkdownLinter::fix(content, &options).expect("fix should succeed");
    assert_eq!(result.content, content);
    assert_eq!(result.applied_fixes, 0);
}

#[test]
fn fix_applies_list_marker_normalization() {
    let content = "- item\n+ item";
    let mut options = LintOptions::default();
    options.rules.insert(
        "MD004".to_string(),
        RuleConfig {
            enabled: true,
            properties: std::collections::HashMap::new(),
        },
    );
    let result = MarkdownLinter::fix(content, &options).expect("fix should succeed");
    assert_ne!(result.content, content);
    let results = MarkdownLinter::lint(&result.content, &options).expect("re-lint should succeed");
    assert!(!results.iter().any(|result| result.rule_id == "MD004"));
}

#[test]
fn fix_applies_multiple_bare_url_fixes_idempotently() {
    let content = "# Title\n\nSee https://example.com and (https://example.org).\n";
    let options = LintOptions::default();
    let result = MarkdownLinter::fix(content, &options).expect("fix should succeed");

    assert_eq!(result.applied_fixes, 2);
    assert_eq!(
        result.content,
        "# Title\n\nSee <https://example.com> and (<https://example.org>).\n"
    );

    let second = MarkdownLinter::fix(&result.content, &options).expect("second fix should succeed");
    assert_eq!(second.applied_fixes, 0);
    assert_eq!(second.content, result.content);
}

#[test]
fn fix_with_results_matches_fix_output() {
    let content = "#Title\n\n- item\n+ item";
    let mut options = LintOptions::default();
    options.rules.insert(
        "MD004".to_string(),
        RuleConfig {
            enabled: true,
            properties: std::collections::HashMap::new(),
        },
    );
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    let direct = MarkdownLinter::fix(content, &options).expect("fix should succeed");
    let reused = MarkdownLinter::fix_with_results(content, &results);
    assert_eq!(direct, reused);
}
