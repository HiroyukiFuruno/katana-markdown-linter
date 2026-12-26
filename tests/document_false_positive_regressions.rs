use katana_markdown_linter::{LintOptions, MarkdownLinter, RuleCatalogService, RuleConfig};
use std::collections::HashMap;

const CONTEXT_SENSITIVE_RULES: &[&str] = &[
    "MD009", "MD011", "MD014", "MD029", "MD034", "MD039", "MD046", "MD049", "MD050", "MD051",
    "MD052", "MD053", "MD054", "MD055", "MD056", "MD058", "MD059", "MD037", "MD038",
];

fn only_rules(rule_ids: &[&str]) -> LintOptions {
    let mut options = LintOptions::default();
    options.rules.insert(
        "md-broken-link".to_string(),
        RuleConfig {
            enabled: false,
            properties: HashMap::new(),
        },
    );

    for rule in RuleCatalogService::implemented_rules() {
        options.rules.insert(
            rule.id,
            RuleConfig {
                enabled: false,
                properties: HashMap::new(),
            },
        );
    }

    for rule_id in rule_ids {
        options.rules.insert(
            (*rule_id).to_string(),
            RuleConfig {
                enabled: true,
                properties: HashMap::new(),
            },
        );
    }

    options
}

fn only_rule(rule_id: &str) -> LintOptions {
    only_rules(&[rule_id])
}

#[test]
fn context_sensitive_rules_still_report_real_markdown_violations() {
    let cases = [
        ("MD011", "(Example)[https://example.com]\n"),
        ("MD014", "```\n$ ls\n$ cat foo\n```\n"),
        ("MD009", "text   \n"),
        ("MD033", "<span>html</span>\n"),
        (
            "MD034",
            "Visit https://example.com and https://example.org now.\n",
        ),
        ("MD037", "* text *\n"),
        ("MD038", "` code `\n"),
        ("MD039", "[ text ](https://example.com)\n"),
        ("MD049", "*one* and _two_\n"),
        ("MD050", "**one** and __two__\n"),
        ("MD052", "[ref][missing]\n"),
        (
            "MD053",
            "[ref]: https://example.com\n[ref]: https://example.org\n",
        ),
        ("MD059", "[link](https://example.com)\n"),
    ];

    for (rule_id, content) in cases {
        let diagnostics =
            MarkdownLinter::lint(content, &only_rule(rule_id)).expect("lint should run");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.rule_id == rule_id),
            "{rule_id} should report a real violation"
        );
    }

    let mut md054_options = only_rule("MD054");
    md054_options
        .rules
        .get_mut("MD054")
        .expect("MD054 is enabled")
        .properties
        .insert("collapsed".to_string(), "false".to_string());
    let diagnostics = MarkdownLinter::lint(
        "[inline](target)\n[ref][]\n[ref]: https://example.com\n",
        &md054_options,
    )
    .expect("lint should run");

    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.rule_id == "MD054"));
}

#[test]
fn md033_ignores_inline_html_inside_code_spans() {
    let diagnostics = MarkdownLinter::lint("``<span>html</span>``\n`<img>\n", &only_rule("MD033"))
        .expect("lint should run");

    assert!(diagnostics.is_empty(), "MD033 diagnostics: {diagnostics:?}");
}

#[test]
fn configured_context_exclusions_are_honored() {
    let mut md010_options = only_rule("MD010");
    md010_options
        .rules
        .get_mut("MD010")
        .expect("MD010 is enabled")
        .properties
        .insert("code_blocks".to_string(), "false".to_string());
    let diagnostics =
        MarkdownLinter::lint("```\na\tb\n```\n`a\tb`\n", &md010_options).expect("lint should run");
    assert!(diagnostics.is_empty(), "MD010 diagnostics: {diagnostics:?}");

    let mut md013_options = only_rule("MD013");
    let md013_config = md013_options
        .rules
        .get_mut("MD013")
        .expect("MD013 is enabled");
    md013_config
        .properties
        .insert("code_blocks".to_string(), "false".to_string());
    md013_config
        .properties
        .insert("headings".to_string(), "false".to_string());
    md013_config
        .properties
        .insert("tables".to_string(), "false".to_string());
    let long_token = "a".repeat(120);
    let content =
        format!("# {long_token}\n\n| H |\n| --- |\n| {long_token} |\n\n```\n{long_token}\n```\n");
    let diagnostics = MarkdownLinter::lint(&content, &md013_options).expect("lint should run");
    assert!(diagnostics.is_empty(), "MD013 diagnostics: {diagnostics:?}");

    let mut md044_options = only_rule("MD044");
    let md044_config = md044_options
        .rules
        .get_mut("MD044")
        .expect("MD044 is enabled");
    md044_config
        .properties
        .insert("names".to_string(), "[\"GitHub\"]".to_string());
    md044_config
        .properties
        .insert("code_blocks".to_string(), "false".to_string());
    let diagnostics = MarkdownLinter::lint("```\ngithub\n```\n`github`\n", &md044_options)
        .expect("lint should run");
    assert!(diagnostics.is_empty(), "MD044 diagnostics: {diagnostics:?}");
}

#[path = "document_false_positive_regressions/mixed_content.rs"]
mod mixed_content;
