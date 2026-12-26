use super::*;
#[test]
fn missing_optional_tools_are_reported_as_skipped_cases() {
    let dir = TestDir::new("missing-tools");
    let (clean, dirty) = write_corpus(dir.path());
    let output = dir.path().join("report.json");
    let summary = dir.path().join("summary.md");

    let result = run_python(&[
        script_path().display().to_string(),
        "--no-hyperfine".to_string(),
        "--runs".to_string(),
        "1".to_string(),
        "--warmup".to_string(),
        "0".to_string(),
        "--tools".to_string(),
        "kml,mado,rumdl".to_string(),
        "--kml".to_string(),
        KML.into(),
        "--mado".to_string(),
        dir.path().join("missing-mado").display().to_string(),
        "--rumdl".to_string(),
        dir.path().join("missing-rumdl").display().to_string(),
        "--mode".to_string(),
        "default".to_string(),
        "--workflow".to_string(),
        "check".to_string(),
        "--clean-corpus".to_string(),
        clean.display().to_string(),
        "--dirty-corpus".to_string(),
        dirty.display().to_string(),
        "--output".to_string(),
        output.display().to_string(),
        "--summary".to_string(),
        summary.display().to_string(),
    ]);
    assert!(
        result.status.success(),
        "benchmark should succeed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let report: Value =
        serde_json::from_str(&fs::read_to_string(output).expect("report should be readable"))
            .expect("report should be json");
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["timing_method"], "fallback");
    assert_eq!(report["runs"], 1);
    assert_eq!(report["warmup"], 0);
    assert!(fs::read_to_string(summary)
        .expect("summary should be readable")
        .contains("Cross-Tool CLI Benchmark"));

    let cases = report["cases"]
        .as_array()
        .expect("cases should be an array");
    assert!(cases.iter().any(|case| {
        case["tool"] == "kml"
            && case["status"] == "measured"
            && case["tool_version"] == env!("CARGO_PKG_VERSION")
            && case["mode"] == "default"
            && case["workflow"] == "check"
            && case["timing_method"] == "fallback"
    }));
    assert!(cases.iter().any(|case| {
        case["tool"] == "mado"
            && case["status"] == "skipped"
            && case["skip_reason"]
                .as_str()
                .expect("skip reason should be a string")
                .contains("binary was not found")
    }));
    assert!(cases.iter().any(|case| {
        case["tool"] == "rumdl"
            && case["status"] == "skipped"
            && case["skip_reason"]
                .as_str()
                .expect("skip reason should be a string")
                .contains("binary was not found")
    }));
}

#[test]
fn fix_workflow_reports_post_fix_validation() {
    let dir = TestDir::new("fix-validation");
    let (clean, dirty) = write_corpus(dir.path());
    let source = dirty.join("doc.md");
    let before = fs::read_to_string(&source).expect("source should be readable");
    let output = dir.path().join("report.json");
    let summary = dir.path().join("summary.md");

    let result = run_python(&[
        script_path().display().to_string(),
        "--no-hyperfine".to_string(),
        "--runs".to_string(),
        "1".to_string(),
        "--warmup".to_string(),
        "0".to_string(),
        "--tools".to_string(),
        "kml".to_string(),
        "--kml".to_string(),
        KML.into(),
        "--mode".to_string(),
        "default".to_string(),
        "--workflow".to_string(),
        "fix".to_string(),
        "--clean-corpus".to_string(),
        clean.display().to_string(),
        "--dirty-corpus".to_string(),
        dirty.display().to_string(),
        "--output".to_string(),
        output.display().to_string(),
        "--summary".to_string(),
        summary.display().to_string(),
    ]);
    assert!(
        result.status.success(),
        "benchmark should succeed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let report: Value =
        serde_json::from_str(&fs::read_to_string(output).expect("report should be readable"))
            .expect("report should be json");
    let case = &report["cases"]
        .as_array()
        .expect("cases should be an array")[0];
    assert_eq!(case["fix_validation"]["status"], "passed");
    assert_eq!(case["fix_validation"]["before_check_exit_code"], 1);
    assert_eq!(case["fix_validation"]["after_check_exit_code"], 0);
    assert_eq!(case["fix_validation"]["source_changed"], false);
    assert!(fs::read_to_string(summary)
        .expect("summary should be readable")
        .contains("fix validation: passed"));
    let after = fs::read_to_string(source).expect("source should be readable after benchmark");
    assert_eq!(
        after, before,
        "benchmark validation must not mutate source corpus"
    );
}
