use crate::rules::markdown::{DiagnosticSeverity, DocumentContext, MarkdownLinterOps};
use crate::{LintOptions, MarkdownLintConfig, MarkdownLinter, RuleConfig};
use serde_json::json;
use std::path::Path;

fn options(id: &str, key: &str, raw: &str) -> LintOptions {
    let mut options = LintOptions::default();
    let rule = RuleConfig {
        enabled: true,
        properties: [(key.into(), raw.into())].into(),
    };
    options.rules.insert(id.into(), rule);
    options
}

#[test]
fn invalid_properties_stop_lint_and_fix_before_edits() {
    for (id, key, raw) in [
        ("MD007", "indent", "-1"),
        ("MD009", "strict", "on"),
        ("MD010", "spaces_per_tab", "0.5"),
        ("MD030", "ol_multi", "bad"),
        ("MD044", "names", "[3]"),
        ("MD051", "ignored_pattern", "["),
        ("MD052", "ignored_labels", "broken"),
        ("MD060", "aligned_delimiter", "2"),
    ] {
        let opts = options(id, key, raw);
        let expected = format!("{id}.{key}");
        let input = "#Title  ";
        let lint = MarkdownLinter::lint(input, &opts).expect_err("invalid setting");
        let fix = MarkdownLinter::fix(input, &opts).expect_err("invalid setting");
        assert!(lint.to_string().contains(&expected), "{lint}");
        assert_eq!(lint, fix);
    }
}

#[test]
fn diagnostics_only_apis_keep_configuration_errors_visible() {
    let path = Path::new("test.md");
    let opts = options("MD043", "headings", "[invalid");
    let rule = MarkdownLinterOps::official_rules()
        .iter()
        .find(|entry| entry.id() == "MD043")
        .unwrap();
    let ctx = DocumentContext::new(path, "# Title");
    for diagnostics in [
        rule.evaluate_context(&ctx, opts.rules.get("MD043")),
        MarkdownLinterOps::evaluate_all(path, "# Title", true, &Default::default(), &opts.rules),
    ] {
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].severity, DiagnosticSeverity::Error);
        assert!(diagnostics[0].message.contains("MD043.headings"));
        assert!(diagnostics[0].fix_info.is_none());
    }
    MarkdownLinter::lint("", &options("MD043", "headings", "null")).expect("nullable");
}

#[test]
fn validate_counts_and_patterns_before_running_rules() {
    let config = MarkdownLintConfig {
        raw: json!({"MD007":{"indent":-1},"MD013":{"line_length":1.5},"MD051":{"ignored_pattern":"["}}),
    };
    let errors = config.validate_cached_rules();
    for key in ["indent", "line_length", "ignored_pattern"] {
        assert!(
            errors
                .iter()
                .any(|error| error.property.as_deref() == Some(key)),
            "{errors:?}"
        );
    }
}
