use katana_markdown_linter::{MarkdownLintConfig, MarkdownLinter};
use serde_json::{json, Value};

fn config(above: Value, below: Value) -> MarkdownLintConfig {
    MarkdownLintConfig {
        raw: json!({
            "default": false,
            "MD022": { "enabled": true, "lines_above": above, "lines_below": below }
        }),
    }
}

fn check_spacing(config: MarkdownLintConfig, text: &str, issues: usize, expected: &str) {
    let options = config.validated_lint_options().expect("valid spacing");
    let diagnostics = MarkdownLinter::lint(text, &options).unwrap();
    assert_eq!(diagnostics.len(), issues);
    let fixed = MarkdownLinter::fix(text, &options).unwrap().content;
    assert_eq!(fixed, expected);
    assert!(MarkdownLinter::lint(&fixed, &options).unwrap().is_empty());
    assert_eq!(
        MarkdownLinter::fix(&fixed, &options).unwrap().content,
        fixed
    );
}

#[test]
fn headings_can_touch_paragraphs_when_unrestricted() {
    let text = "intro\n# One\ntext\n## Two\nend\n";
    check_spacing(config(json!(-1), json!(0)), text, 0, text);
    check_spacing(config(json!([0, -1]), json!(-1)), text, 0, text);
}

#[test]
fn levels_use_independent_gaps_and_default_to_one() {
    check_spacing(
        config(json!([-1, 2]), json!([0, -1])),
        "intro\n# One\ntext\n## Two\nbody\n### Three\nend\n",
        2,
        "intro\n# One\ntext\n\n\n## Two\nbody\n\n### Three\n\nend\n",
    );
}

#[test]
fn only_missing_lines_are_inserted() {
    check_spacing(
        config(json!(2), json!(2)),
        "intro\n\n# One\ntext\n\n\n\n## Two\n\n\n\nend\n",
        1,
        "intro\n\n\n# One\n\n\ntext\n\n\n\n## Two\n\n\n\nend\n",
    );
}

#[test]
fn adjacent_headings_share_the_larger_spacing_requirement() {
    let text = "# One\n## Two\n";
    let expected = "# One\n\n\n\n## Two\n";
    check_spacing(config(json!(2), json!(3)), text, 2, expected);
    check_spacing(config(json!(3), json!(2)), text, 2, expected);
    check_spacing(config(json!(3), json!(2)), "# One\n\n## Two\n", 2, expected);
}

#[test]
fn only_the_md022_sentinel_is_exempt_from_nonnegative_counts() {
    for invalid in [json!(-2), json!([1, -2]), json!(1.5), json!(["1"])] {
        assert!(config(invalid.clone(), json!(1))
            .validated_lint_options()
            .is_err());
        assert!(config(json!(1), invalid).validated_lint_options().is_err());
    }
    let other = MarkdownLintConfig {
        raw: json!({"MD007": {"indent": -1}}),
    };
    assert!(other.validated_lint_options().is_err());
}

#[test]
fn schema_describes_the_sentinel_for_both_names_and_both_forms() {
    let schema = MarkdownLintConfig::schema();
    for name in ["MD022", "blanks-around-headings"] {
        let settings = &schema["properties"][name]["anyOf"][1]["properties"];
        for side in ["lines_above", "lines_below"] {
            let counts = &settings[side]["anyOf"];
            assert_eq!(counts[0]["minimum"], -1);
            assert_eq!(counts[1]["items"]["minimum"], -1);
        }
    }
}
