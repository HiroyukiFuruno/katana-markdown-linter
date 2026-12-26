use super::*;

#[test]
fn overlapping_fix_ranges_are_detectable_before_application() {
    let first = LintResult {
        rule_id: "TEST001".to_string(),
        rule_name: "first".to_string(),
        message: "first".to_string(),
        message_id: "rule.generic".to_string(),
        message_params: katana_markdown_linter::i18n::MessageCatalog::diagnostic_message_params(
            "TEST001", "first", "first",
        ),
        severity: Default::default(),
        line: 1,
        column: 1,
        end_line: 1,
        end_column: 3,
        fix: Some(katana_markdown_linter::Fix {
            range: Range {
                start_line: 1,
                start_column: 1,
                end_line: 1,
                end_column: 3,
            },
            replacement: "A".to_string(),
            safety: katana_markdown_linter::FixSafety::Safe,
        }),
    };
    let mut second = first.clone();
    second.rule_id = "TEST002".to_string();
    second.fix.as_mut().expect("fix exists").range.start_column = 2;

    assert!(has_overlapping_fix_ranges(&[first, second]));
}
