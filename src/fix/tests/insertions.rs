use super::*;

#[test]
fn applies_identical_insertions_at_the_same_offset_once() {
    let content = "abc";
    let insertion = Range {
        start_line: 1,
        start_column: 2,
        end_line: 1,
        end_column: 2,
    };
    let fixed = FixApplicator::apply(
        &[
            result("MD018", insertion.clone(), "X"),
            result("MD019", insertion, "X"),
        ],
        content,
        false,
    );

    assert_eq!(fixed.content, "aXbc");
    assert_eq!(fixed.applied_fixes, 1);
    assert_eq!(
        fixed.details.iter().filter(|detail| detail.applied).count(),
        1
    );
}

#[test]
fn conflicting_same_offset_insertions_choose_deterministically() {
    let content = "abc";
    let insertion = Range {
        start_line: 1,
        start_column: 2,
        end_line: 1,
        end_column: 2,
    };
    let first = result("RULE_Z", insertion.clone(), "z");
    let second = result("RULE_A", insertion, "a");
    let forward = FixApplicator::apply(&[first.clone(), second.clone()], content, false);
    let reverse = FixApplicator::apply(&[second, first], content, false);

    assert_eq!(forward.content, "aabc");
    assert_eq!(reverse.content, forward.content);
    assert_eq!(forward.applied_fixes, 1);
    assert_eq!(reverse.applied_fixes, 1);
}

#[test]
fn adjacent_non_overlapping_edits_are_both_applied() {
    let edits = [(1, "RULE_A", "A"), (2, "RULE_B", "B")].map(|(column, rule, replacement)| {
        result(
            rule,
            Range {
                start_line: 1,
                start_column: column,
                end_line: 1,
                end_column: column + 1,
            },
            replacement,
        )
    });
    let fixed = FixApplicator::apply(&edits, "ab", false);
    assert_eq!(fixed.content, "AB");
    assert_eq!(fixed.applied_fixes, 2);
}
