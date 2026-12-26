use katana_markdown_linter::rules::markdown::MarkdownLinterOps;
use katana_markdown_linter::{
    ConfigErrorKind, LintOptions, LintResult, MarkdownLintConfig, MarkdownLinter, Range,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;

fn matrix() -> Value {
    serde_json::from_str(include_str!("fixtures/rule-fixture-matrix.json"))
        .expect("fixture matrix should deserialize")
}

fn rules(matrix: &Value) -> &[Value] {
    matrix["rules"]
        .as_array()
        .expect("rules should be an array")
}

fn rule_id(rule: &Value) -> &str {
    rule["rule_id"]
        .as_str()
        .expect("rule fixture should have rule_id")
}

fn cases<'a>(rule: &'a Value, field: &str) -> impl Iterator<Item = &'a Value> {
    rule[field]
        .as_array()
        .expect("fixture field should be an array")
        .iter()
}

fn optional_cases<'a>(rule: &'a Value, field: &str) -> impl Iterator<Item = &'a Value> {
    rule.get(field)
        .map(|v| {
            v.as_array()
                .expect("present fixture group should be an array")
        })
        .into_iter()
        .flatten()
}

fn case_name(case: &Value) -> &str {
    case["name"]
        .as_str()
        .expect("fixture case should have a name")
}

fn case_source(case: &Value) -> &str {
    case["source"]
        .as_str()
        .expect("fixture case should have source")
}

fn options_for_case(case: &Value) -> LintOptions {
    let Some(raw) = case.get("config") else {
        return LintOptions::default();
    };
    MarkdownLintConfig { raw: raw.clone() }
        .validated_lint_options()
        .unwrap_or_else(|error| panic!("invalid config for {}: {error}", case_name(case)))
}

fn expected_output(case: &Value) -> &str {
    case["expected"]
        .as_str()
        .expect("a fix must specify its expected output")
}

#[test]
#[should_panic(expected = "invalid config for malformed")]
fn malformed_fixture_is_not_evaluated_with_default_settings() {
    options_for_case(&serde_json::json!({
        "name": "malformed", "config": {"MD007": {"enabled": "yes"}}
    }));
}

#[test]
#[should_panic(expected = "present fixture group should be an array")]
fn present_malformed_optional_group_cannot_skip_cases() {
    let rule = serde_json::json!({"unsafe_fix": null});
    assert_eq!(optional_cases(&rule, "unsafe_fix").count(), 0);
}

#[test]
#[should_panic(expected = "a fix must specify its expected output")]
fn missing_expected_output_is_not_an_empty_fix() {
    expected_output(&serde_json::json!({}));
}

#[test]
fn fixture_matrix_can_be_loaded_by_harness() {
    let matrix = matrix();
    let active = MarkdownLinterOps::get_official_rules()
        .into_iter()
        .filter_map(|rule| rule.official_meta().map(|meta| meta.code.to_string()))
        .collect::<HashSet<_>>();

    assert_eq!(matrix["summary"]["manual_required"].as_u64(), Some(13));
    assert!(rules(&matrix)
        .iter()
        .all(|rule| active.contains(rule_id(rule))));
}

fn has_overlapping_fix_ranges(results: &[LintResult]) -> bool {
    let fixes = results
        .iter()
        .filter_map(|result| result.fix.as_ref().map(|fix| (&result.rule_id, &fix.range)))
        .collect::<Vec<_>>();

    for (idx, (left_rule, left)) in fixes.iter().enumerate() {
        for (right_rule, right) in fixes.iter().skip(idx + 1) {
            if left_rule == right_rule || left.start_line != right.start_line {
                continue;
            }
            if left.start_column < right.end_column && right.start_column < left.end_column {
                return true;
            }
        }
    }
    false
}

#[path = "rule_fixture_harness/execution.rs"]
mod execution;

#[path = "rule_fixture_harness/boundaries.rs"]
mod boundaries;

#[path = "rule_fixture_harness/catalog.rs"]
mod catalog;

#[path = "rule_fixture_harness/conflicts.rs"]
mod conflicts;
