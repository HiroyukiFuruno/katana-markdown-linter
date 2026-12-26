use katana_markdown_linter::rules::markdown::{
    DocumentContext, EmphasisStyleRule, MarkdownRule, NoReversedLinksRule, StrongStyleRule,
};
use katana_markdown_linter::{LintOptions, MarkdownLinter, RuleCatalogService, RuleConfig};
use std::collections::HashMap;
use std::path::Path;

fn context(source: &str) -> DocumentContext<'_> {
    DocumentContext::new(Path::new("inline-escape.md"), source)
}

fn options_with_styles(styles: &[(&str, &str)]) -> LintOptions {
    let mut options = LintOptions::default();
    for rule in RuleCatalogService::implemented_rules() {
        options.rules.insert(
            rule.id.to_string(),
            RuleConfig {
                enabled: false,
                properties: HashMap::new(),
            },
        );
    }
    for (rule_id, style) in styles {
        options.rules.insert(
            (*rule_id).to_string(),
            RuleConfig {
                enabled: true,
                properties: [("style".to_owned(), (*style).to_owned())]
                    .into_iter()
                    .collect(),
            },
        );
    }
    options
}

#[test]
fn escaped_reversed_link_delimiters_remain_literal() {
    let source = r"\(example\)[https://example.com]";
    let diagnostics = NoReversedLinksRule.evaluate_context(&context(source), None);

    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn odd_and_even_backslash_parity_controls_reversed_link_openers() {
    let escaped = r"\(example)[https://example.com]";
    let active = r"\\(example)[https://example.com]";

    assert!(NoReversedLinksRule
        .evaluate_context(&context(escaped), None)
        .is_empty());
    assert_eq!(
        NoReversedLinksRule
            .evaluate_context(&context(active), None)
            .len(),
        1
    );
}

#[test]
fn escaped_emphasis_marker_does_not_choose_md049_inferred_style() {
    let source = r"\*literal* and _valid_";
    let diagnostics = EmphasisStyleRule.evaluate_context(&context(source), None);

    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn even_backslash_run_leaves_emphasis_delimiter_active() {
    let source = r"\\*literal* and _valid_";
    let diagnostics = EmphasisStyleRule.evaluate_context(&context(source), None);

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].fix_info.as_ref().unwrap().replacement,
        "*valid*"
    );
}

#[test]
fn escaped_strong_marker_does_not_choose_md050_inferred_style() {
    let source = r"\**literal** and __valid__";
    let diagnostics = StrongStyleRule.evaluate_context(&context(source), None);

    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn escaped_emphasis_closer_does_not_close_an_incomplete_candidate() {
    let source = r"*literal\* and _valid_";
    assert!(EmphasisStyleRule
        .evaluate_context(&context(source), None)
        .is_empty());
}

#[test]
fn escaped_strong_closer_does_not_close_an_incomplete_candidate() {
    let source = r"**literal\** and __valid__";
    assert!(StrongStyleRule
        .evaluate_context(&context(source), None)
        .is_empty());
}

#[path = "inline_escape_regressions/flanking.rs"]
mod flanking;

#[path = "inline_escape_regressions/nesting.rs"]
mod nesting;

#[path = "inline_escape_regressions/safety.rs"]
mod safety;
