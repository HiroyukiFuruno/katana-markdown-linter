use super::*;

#[test]
fn casefold_colliding_ids_use_distinct_execution_paths_and_real_cli_samples() {
    let root = workspace_root();
    let workspace = TestDir::new("document-answer-casefold-id");
    let dir = workspace.path();
    let input_a = dir.join("a.md");
    let input_b = dir.join("b.md");
    let answer_a = dir.join("a_answer.md");
    let answer_b = dir.join("b_answer.md");
    let manifest = dir.join("manifest.json");
    let config = dir.join(".markdownlint.json");
    let report = dir.join("report.json");

    fs::write(&input_a, "#Title\n").expect("first input should be written");
    fs::write(&input_b, "#SecondTitle\n").expect("second input should be written");
    fs::write(&answer_a, "# Title\n").expect("first answer should be written");
    fs::write(&answer_b, "# SecondTitle\n").expect("second answer should be written");
    fs::write(&config, "{\"default\":false,\"MD018\":true}\n").expect("config should be written");
    let mut first = mini_sample("Case-ID", &input_a, &answer_a);
    let mut second = mini_sample("case-id", &input_b, &answer_b);
    first["source_path"] = json!("mini/Case-ID.md");
    second["source_path"] = json!("mini/case-id.md");
    write_json(
        &manifest,
        &json!({
            "schema_version": 1,
            "license_allowlist": ["MIT"],
            "samples": [first, second]
        }),
    );

    let allocator = Command::new("python3")
        .arg("-c")
        .arg("import pathlib,sys; sys.path.insert(0,sys.argv[1]); from document_answer_manifest import Manifest,execution_path; m=Manifest(pathlib.Path(sys.argv[2])); a,b=m.samples; root=pathlib.Path(sys.argv[3]); assert execution_path(a,root) != execution_path(b,root); assert execution_path(a,root).name == 'sample-000001.md'; assert execution_path(b,root).name == 'sample-000002.md'; assert execution_path(a,root,answer=True).name == 'sample-000001_answer.md'; assert execution_path(b,root,answer=True).name == 'sample-000002_answer.md'")
        .arg(root.join("scripts/ci"))
        .arg(&manifest)
        .arg(dir)
        .output()
        .expect("execution path allocator probe should start");
    assert!(
        allocator.status.success(),
        "casefold IDs should map to separate stable physical names\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&allocator.stdout),
        String::from_utf8_lossy(&allocator.stderr)
    );

    let output = Command::new("python3")
        .arg(root.join("scripts/ci/document-answer-fix.py"))
        .arg("--manifest")
        .arg(&manifest)
        .arg("--config")
        .arg(&config)
        .arg("--report")
        .arg(&report)
        .arg("--minimum-public")
        .arg("1")
        .arg("--minimum-original")
        .arg("0")
        .arg("--")
        .arg(env!("CARGO_BIN_EXE_kml"))
        .output()
        .expect("document answer runner should start");
    assert!(
        output.status.success(),
        "runner should process both casefold IDs independently\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let evidence = read_json(&report);
    assert_eq!(evidence["summary"]["mismatches"], 0);
    assert_eq!(evidence["summary"]["fix_pass_exit_codes"], json!([0, 0, 0]));
    let samples = evidence["samples"]
        .as_array()
        .expect("sample reports should exist");
    assert_eq!(samples.len(), 2);
    assert_eq!(samples[0]["id"], "Case-ID");
    assert_eq!(samples[0]["matched"], true);
    assert_eq!(samples[1]["id"], "case-id");
    assert_eq!(samples[1]["matched"], true);
    assert_eq!(evidence["summary"]["answer_fix_changes"], 0);
    assert!(evidence["release_blocking_issues"]
        .as_array()
        .unwrap()
        .is_empty());
}

#[test]
fn original_064_nested_style_answer_preserves_commonmark_events() {
    let root = workspace_root().join("tests/fixtures/document-answer-fix/original");
    let input = fs::read_to_string(root.join("original-064.md"))
        .expect("original-064 input should be readable");
    let answer = fs::read_to_string(root.join("original-064_answer.md"))
        .expect("original-064 answer should be readable");

    assert_ne!(input, answer, "nested emphasis style should be normalized");
    assert_eq!(commonmark_events(&input), commonmark_events(&answer));
}
