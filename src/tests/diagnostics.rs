use super::*;

#[test]
fn lint_reports_heading_increment_violation() {
    let content = "# title\n\n### skipped heading";
    let options = LintOptions::default();
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD001"));
}

#[test]
fn lint_reports_regex_based_rule_violations() {
    let content = "\n\n\nReversed (link)[https://example.com]\n\nhttps://example.com";
    let options = LintOptions::default();
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD011"));
    assert!(results.iter().any(|result| result.rule_id == "MD034"));
}

#[test]
fn lint_reports_atx_heading_spacing_violations() {
    let content = "#Title\n##  Title";
    let options = LintOptions::default();
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD018"));
    assert!(results.iter().any(|result| result.rule_id == "MD019"));
}

#[test]
fn lint_reports_closed_atx_spacing_variants() {
    let content = "#Title#\n##  Title  ##";
    let options = LintOptions::default();
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD020"));
    assert!(results.iter().any(|result| result.rule_id == "MD021"));
}

#[test]
fn lint_reports_blockquote_spacing_variants() {
    let content = ">  too many";
    let options = LintOptions::default();
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD027"));
}

#[test]
fn lint_reports_line_length_violation() {
    let content =
        "abcdefghijklmnopqrstuvwxyz abcdefghijklmnopqrstuvwxyz abcdefghijklmnopqrstuvwxyz abcdefgh";
    let options = LintOptions::default();
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD013"));
}

#[test]
fn lint_reports_list_indentation_violation() {
    let content = "   - item";
    let options = LintOptions::default();
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD007"));
}

#[test]
fn lint_reports_list_indent_rule_violation() {
    let content = "- item\n  - nested\n   - inconsistent";
    let options = LintOptions::default();
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD005"));
}

#[test]
fn lint_reports_multiple_blank_lines() {
    let content = "first\n\n\nsecond\n";
    let options = LintOptions::default();
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD012"));
}

#[test]
fn lint_reports_blockquote_spacing_violation() {
    let content = ">  quote";
    let options = LintOptions::default();
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD027"));
}
