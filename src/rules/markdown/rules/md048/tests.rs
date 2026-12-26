use crate::{LintOptions, MarkdownLinter, RuleConfig};
use std::collections::HashMap;

fn md048_options(style: &str) -> LintOptions {
    let mut rules = HashMap::new();
    rules.insert(
        "MD048".to_string(),
        RuleConfig {
            enabled: true,
            properties: HashMap::from([("style".to_string(), style.to_string())]),
        },
    );
    LintOptions {
        rules,
        ..LintOptions::default()
    }
}

#[test]
fn fixes_mixed_fence_style_to_first_style_when_consistent() {
    let content = "```rust\ncode\n```\n\n~~~text\ncode\n~~~\n";
    let results = MarkdownLinter::lint(content, &LintOptions::default()).expect("lint runs");
    let md048 = results
        .iter()
        .find(|result| result.rule_id == "MD048")
        .expect("MD048 diagnostic exists");

    assert_eq!(md048.line, 5);
    assert!(md048.fix.is_some());
    let fixed = MarkdownLinter::fix_with_results(content, &results);
    assert_eq!(fixed.content, "```rust\ncode\n```\n\n```text\ncode\n```\n");
}

#[test]
fn fixes_configured_tilde_style() {
    let content = "```rust\ncode\n```\n";
    let results = MarkdownLinter::lint(content, &md048_options("tilde")).expect("lint runs");

    assert!(results
        .iter()
        .find(|result| result.rule_id == "MD048")
        .expect("MD048 diagnostic exists")
        .fix
        .is_some());
    let fixed = MarkdownLinter::fix_with_results(content, &results);
    assert_eq!(fixed.content, "~~~rust\ncode\n~~~\n");
}

#[test]
fn fixes_configured_backtick_style() {
    let content = "~~~rust\ncode\n~~~\n";
    let results = MarkdownLinter::lint(content, &md048_options("backtick")).expect("lint runs");

    let fixed = MarkdownLinter::fix_with_results(content, &results);
    assert_eq!(fixed.content, "```rust\ncode\n```\n");
}

#[test]
fn keeps_diagnostic_but_skips_fix_when_target_marker_collides_inside_block() {
    let content = "```rust\ncode\n```\n\n~~~~\n```text\nnested\n```\n~~~~\n";
    let results = MarkdownLinter::lint(content, &LintOptions::default()).expect("lint runs");
    let md048 = results
        .iter()
        .find(|result| result.rule_id == "MD048")
        .expect("MD048 diagnostic exists");

    assert!(md048.fix.is_none());
}

#[test]
fn keeps_diagnostic_but_skips_fix_for_unclosed_fence() {
    let content = "```rust\ncode\n```\n\n~~~text\ncode\n";
    let results = MarkdownLinter::lint(content, &LintOptions::default()).expect("lint runs");
    let md048 = results
        .iter()
        .find(|result| result.rule_id == "MD048")
        .expect("MD048 diagnostic exists");

    assert!(md048.fix.is_none());
}
