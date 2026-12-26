use super::*;

#[test]
fn document_answer_runner_reports_answer_validation_summary() {
    let case = DocumentAnswerCase::new("answer-validation-clean");
    case.write_sample("#Title\n", "# Title\n");
    case.write_config("{ \"default\": false, \"MD018\": true }\n");
    case.write_manifest("MD018");

    let output = case.run();

    assert!(
        output.status.success(),
        "runner failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let report = case.report();
    assert_eq!(report["summary"]["mismatches"], 0);
    assert_eq!(report["summary"]["answer_diagnostics"], 0);
    assert_eq!(report["summary"]["answer_fix_changes"], 0);
}

#[test]
fn document_answer_runner_reports_stable_remaining_diagnostics() {
    let case = DocumentAnswerCase::new("answer-validation-diagnostic");
    let line = "This answer fixture keeps an overlong line that cannot be repaired by the fixer, so it must be rejected by answer validation.\n";
    case.write_sample(line, line);
    case.write_config(r#"{ "default": false, "MD013": true }"#);
    case.write_manifest("MD013");

    let output = case.run();

    assert!(
        output.status.success(),
        "runner should accept stable non-fixable diagnostics\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let report = case.report();
    assert_eq!(report["summary"]["mismatches"], 0);
    assert!(
        report["summary"]["answer_diagnostics"]
            .as_u64()
            .unwrap_or(0)
            > 0,
        "answer diagnostics should be reported"
    );
    assert_eq!(report["summary"]["answer_fix_changes"], 0);
    assert_eq!(
        report["release_blocking_issues"]
            .as_array()
            .expect("release blockers should be an array")
            .len(),
        0
    );
}

#[test]
fn document_answer_runner_blocks_answers_changed_by_second_fix() {
    let case = DocumentAnswerCase::new("answer-validation-fix-change");
    case.write_sample("# Title\n", "#Title\n");
    case.write_config("{ \"default\": false, \"MD018\": true }\n");
    case.write_manifest("MD018");

    let output = case.run();

    assert!(
        !output.status.success(),
        "runner should reject answer fixtures that change when fixed again"
    );
    let report = case.report();
    assert!(
        report["summary"]["answer_fix_changes"]
            .as_u64()
            .unwrap_or(0)
            > 0,
        "answer fix changes should be reported"
    );
    assert!(
        report["release_blocking_issues"]
            .as_array()
            .expect("release blockers should be an array")
            .iter()
            .any(|issue| issue
                .as_str()
                .unwrap_or("")
                .contains("changes when fixed again")),
        "second-pass answer fix changes should block release"
    );
}
