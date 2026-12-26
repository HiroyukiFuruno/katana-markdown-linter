use super::*;
use crate::types::{Fix, FixSafety, Range, Severity};

fn result(rule_id: &str, range: Range, replacement: &str) -> LintResult {
    LintResult {
        rule_id: rule_id.to_string(),
        rule_name: String::new(),
        message: String::new(),
        message_id: "rule.generic".to_string(),
        message_params: crate::i18n::MessageCatalog::diagnostic_message_params(rule_id, "", ""),
        severity: Severity::Warning,
        line: range.start_line,
        column: range.start_column,
        end_line: range.end_line,
        end_column: range.end_column,
        fix: Some(Fix {
            range,
            replacement: replacement.to_string(),
            safety: FixSafety::Safe,
        }),
    }
}

#[test]
fn applies_multi_line_fix_ranges() {
    let content = "# Title\n\n\nParagraph\n";
    let fixed = FixApplicator::apply(
        &[result(
            "MD012",
            Range {
                start_line: 3,
                start_column: 1,
                end_line: 4,
                end_column: 1,
            },
            "",
        )],
        content,
        false,
    );

    assert_eq!(fixed.content, "# Title\n\nParagraph\n");
    assert_eq!(fixed.applied_fixes, 1);
}

fn overlapping_heading_fixes() -> FixResult {
    const REPLACED_PREFIX: &str = "#T";
    FixApplicator::apply(
        &[
            result(
                "A",
                Range {
                    start_line: 1,
                    start_column: 2,
                    end_line: 1,
                    end_column: 2,
                },
                " ",
            ),
            result(
                "B",
                Range {
                    start_line: 1,
                    start_column: 1,
                    end_line: 1,
                    end_column: REPLACED_PREFIX.len() + 1,
                },
                "## ",
            ),
        ],
        "#Title\n",
        false,
    )
}

#[test]
fn skips_overlapping_fix_ranges() {
    let fixed = overlapping_heading_fixes();
    assert_eq!(fixed.content, "# Title\n");
    assert_eq!(fixed.applied_fixes, 1);
}

#[test]
fn fix_detail_applied_true_for_accepted_edit() {
    let content = "# Title\n\n\nParagraph\n";
    let range = Range {
        start_line: 3,
        start_column: 1,
        end_line: 4,
        end_column: 1,
    };
    let fixed = FixApplicator::apply(&[result("MD012", range.clone(), "")], content, false);

    assert_eq!(fixed.applied_fixes, 1);
    assert_eq!(fixed.details.len(), 1);
    assert_eq!(fixed.details[0].rule_id, "MD012");
    assert_eq!(fixed.details[0].range, range);
    assert!(fixed.details[0].applied);
}

#[test]
fn fix_detail_applied_false_for_skipped_edit() {
    let fixed = overlapping_heading_fixes();
    assert_eq!(fixed.applied_fixes, 1);
    assert_eq!(fixed.details.len(), 2);
    let applied: Vec<_> = fixed.details.iter().filter(|d| d.applied).collect();
    let skipped: Vec<_> = fixed.details.iter().filter(|d| !d.applied).collect();
    assert_eq!(applied.len(), 1);
    assert_eq!(skipped.len(), 1);
    assert_eq!(
        fixed.applied_fixes,
        fixed.details.iter().filter(|d| d.applied).count()
    );
}

#[test]
fn no_op_fix_is_not_counted_as_applied() {
    let content = "# Title\n";
    let fixed = FixApplicator::apply(
        &[result(
            "MD018",
            Range {
                start_line: 1,
                start_column: 1,
                end_line: 1,
                end_column: 2,
            },
            "#",
        )],
        content,
        false,
    );

    assert_eq!(fixed.content, content);
    assert_eq!(fixed.applied_fixes, 0);
    assert_eq!(fixed.details.len(), 1);
    assert!(!fixed.details[0].applied);
}

mod positions;

mod insertions;
