use super::*;

#[test]
fn check_pass_and_fail_fixtures_execute() {
    let matrix = matrix();

    for rule in rules(&matrix) {
        for case in cases(rule, "check_pass") {
            let options = options_for_case(case);
            let diagnostics =
                MarkdownLinter::lint(case_source(case), &options).expect("lint should run");
            assert!(
                diagnostics
                    .iter()
                    .all(|diagnostic| diagnostic.rule_id != rule_id(rule)),
                "{} / {} unexpectedly failed",
                rule_id(rule),
                case_name(case)
            );
        }
        for case in cases(rule, "check_fail") {
            let options = options_for_case(case);
            let diagnostics =
                MarkdownLinter::lint(case_source(case), &options).expect("lint should run");
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.rule_id == rule_id(rule)),
                "{} / {} did not report expected violation",
                rule_id(rule),
                case_name(case)
            );
        }
    }
}

#[test]
fn fix_fixtures_compare_before_and_after() {
    let matrix = matrix();

    for rule in rules(&matrix) {
        for case in cases(rule, "fix") {
            let options = options_for_case(case);
            let fixed = MarkdownLinter::fix(case_source(case), &options).expect("fix should run");
            assert_eq!(
                fixed.content,
                expected_output(case),
                "{} / {} fix output differed",
                rule_id(rule),
                case_name(case)
            );
            let fixed_again =
                MarkdownLinter::fix(&fixed.content, &options).expect("second fix should run");
            assert_eq!(
                fixed_again.content,
                fixed.content,
                "{} / {} fix output was not idempotent",
                rule_id(rule),
                case_name(case)
            );
        }
    }
}

#[test]
fn unsafe_fix_fixtures_compare_before_and_after() {
    let matrix = matrix();

    for rule in rules(&matrix) {
        for case in optional_cases(rule, "unsafe_fix") {
            let options = options_for_case(case);
            let diagnostics =
                MarkdownLinter::lint(case_source(case), &options).expect("lint should run");
            assert!(
                diagnostics.iter().any(|diagnostic| {
                    diagnostic.rule_id == rule_id(rule)
                        && diagnostic.fix.as_ref().is_some_and(|fix| {
                            fix.safety == katana_markdown_linter::FixSafety::Unsafe
                        })
                }),
                "{} / {} did not expose expected unsafe fix",
                rule_id(rule),
                case_name(case)
            );
            let fixed =
                MarkdownLinter::fix_with_results_including_unsafe(case_source(case), &diagnostics);
            assert_eq!(
                fixed.content,
                expected_output(case),
                "{} / {} unsafe fix output differed",
                rule_id(rule),
                case_name(case)
            );
        }
    }
}

#[test]
fn config_valid_and_invalid_fixtures_execute() {
    let matrix = matrix();
    let configurable_rules = MarkdownLinterOps::get_user_configurable_rules();

    for rule in rules(&matrix) {
        for case in cases(rule, "config_valid") {
            let config = MarkdownLintConfig {
                raw: serde_json::from_str(case_source(case)).expect("valid fixture should parse"),
            };
            let errors = config.validate(&configurable_rules);
            assert!(
                errors.is_empty(),
                "{} / {} expected valid config, got {:?}",
                rule_id(rule),
                case_name(case),
                errors
            );
        }
        for case in cases(rule, "config_invalid") {
            let config = MarkdownLintConfig {
                raw: serde_json::from_str(case_source(case)).expect("invalid fixture should parse"),
            };
            let errors = config.validate(&configurable_rules);
            assert!(
                !errors.is_empty(),
                "{} / {} expected invalid config",
                rule_id(rule),
                case_name(case)
            );
        }
    }
}

#[test]
fn edge_case_fixtures_execute() {
    let matrix = matrix();

    for rule in rules(&matrix) {
        for case in cases(rule, "edge") {
            let options = options_for_case(case);
            let diagnostics =
                MarkdownLinter::lint(case_source(case), &options).expect("lint should run");
            match case["expected"].as_str() {
                Some(expected) => assert!(
                    diagnostics
                        .iter()
                        .any(|diagnostic| diagnostic.rule_id == expected),
                    "{} / {} did not report expected edge violation",
                    rule_id(rule),
                    case_name(case)
                ),
                None => assert!(
                    diagnostics
                        .iter()
                        .all(|diagnostic| diagnostic.rule_id != rule_id(rule)),
                    "{} / {} unexpectedly reported edge violation",
                    rule_id(rule),
                    case_name(case)
                ),
            }
        }
    }
}
