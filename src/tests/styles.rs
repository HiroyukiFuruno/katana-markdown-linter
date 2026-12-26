use super::*;

#[test]
fn lint_reports_table_rules() {
    let content = "Intro\n| a | b |\n| --- | --- |\n| 1 | 2 | 3 |\n\n|x| y |\n|---|---|\n| z | q |\n[click here](#target)";
    let options = LintOptions::default();
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD056"));
    assert!(results.iter().any(|result| result.rule_id == "MD058"));
    assert!(results.iter().any(|result| result.rule_id == "MD059"));
    assert!(results.iter().any(|result| result.rule_id == "MD060"));
}

#[test]
fn lint_reports_style_and_link_variants() {
    let content = "No heading here.\n\n```rust\ncode\n```\n~~~\ncode\n~~~\n    indented\n*em* and _em_\n**strong** and __strong__\nmarkdownlint and github\nlink [fragment](#frag)\n[ref][]\n[dup]: https://example.com\n[dup]: https://example.com/2\ninline [link](https://example.com)\n| a | b |\n|---|---\n  c | d\n";
    let options = LintOptions::default();
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD046"));
    assert!(results.iter().any(|result| result.rule_id == "MD048"));
    assert!(results.iter().any(|result| result.rule_id == "MD049"));
    assert!(results.iter().any(|result| result.rule_id == "MD050"));
    assert!(results.iter().any(|result| result.rule_id == "MD051"));
    assert!(results.iter().any(|result| result.rule_id == "MD052"));
    assert!(results.iter().any(|result| result.rule_id == "MD053"));
    assert!(results.iter().any(|result| result.rule_id == "MD055"));
}

#[test]
fn lint_reports_configured_proper_names_and_link_style() {
    let content = "markdownlint and github\n[inline](target)\n[ref][]\n[ref]: target\n";
    let mut options = LintOptions::default();
    options.rules.insert(
        "MD044".to_string(),
        RuleConfig {
            enabled: true,
            properties: [(
                "names".to_string(),
                "[\"Markdownlint\",\"GitHub\"]".to_string(),
            )]
            .into_iter()
            .collect(),
        },
    );
    options.rules.insert(
        "MD054".to_string(),
        RuleConfig {
            enabled: true,
            properties: [("collapsed".to_string(), "false".to_string())]
                .into_iter()
                .collect(),
        },
    );

    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD044"));
    assert!(results.iter().any(|result| result.rule_id == "MD054"));
}

#[test]
fn lint_reports_spacing_inside_emphasis_and_code() {
    let content = "This is * spaced * text and ` code ` span.";
    let options = LintOptions::default();
    let results = MarkdownLinter::lint(content, &options).expect("lint should succeed");
    assert!(results.iter().any(|result| result.rule_id == "MD037"));
    assert!(results.iter().any(|result| result.rule_id == "MD038"));
}
