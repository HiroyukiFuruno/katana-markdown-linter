#[path = "cross_tool_cli_benchmark/reports.rs"]
mod reports;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
#[path = "support/workspace.rs"]
mod workspace;
use workspace::TestDir;
const KML: &str = env!("CARGO_BIN_EXE_kml");
fn script_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/bench/cross-tool-cli-benchmark.py")
}

fn write_corpus(root: &Path) -> (PathBuf, PathBuf) {
    let clean = root.join("clean");
    let dirty = root.join("dirty");
    fs::create_dir_all(&clean).expect("clean corpus should be created");
    fs::create_dir_all(&dirty).expect("dirty corpus should be created");
    fs::write(clean.join("doc.md"), "# Clean\n\nText.\n")
        .expect("clean document should be written");
    fs::write(dirty.join("doc.md"), "#Dirty\n").expect("dirty document should be written");
    (clean, dirty)
}

fn run_python(args: &[String]) -> std::process::Output {
    Command::new("python3")
        .args(args)
        .output()
        .expect("python3 should execute benchmark script")
}

fn run_case(workflow: &str, kind: &str, corpus: &Path) -> std::process::Output {
    run_python(&[
        script_path().display().to_string(),
        "run-case".into(),
        "--tool".into(),
        "kml".into(),
        "--binary".into(),
        KML.into(),
        "--mode".into(),
        "default".into(),
        "--workflow".into(),
        workflow.into(),
        "--corpus-kind".into(),
        kind.into(),
        "--corpus".into(),
        corpus.display().to_string(),
    ])
}

#[test]
fn dirty_check_violation_exit_code_is_normalized() {
    let dir = TestDir::new("dirty-normalized");
    let (_clean, dirty) = write_corpus(dir.path());
    let result = run_case("check", "dirty", &dirty);
    assert!(
        result.status.success(),
        "dirty violation exit should be normalized\nstderr:\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn clean_check_non_zero_exit_is_a_failure() {
    let dir = TestDir::new("clean-failure");
    let (clean, _dirty) = write_corpus(dir.path());
    fs::write(clean.join("doc.md"), "#Dirty\n").expect("create violation in clean input");
    let result = run_case("check", "clean", &clean);
    assert!(!result.status.success(), "clean non-zero exit should fail");
}

#[test]
fn fix_workflow_uses_temporary_workspace_copy() {
    let dir = TestDir::new("fix-copy");
    let (_clean, dirty) = write_corpus(dir.path());
    let source = dirty.join("doc.md");
    let before = fs::read_to_string(&source).expect("source should be readable");
    let result = run_case("fix", "dirty", &dirty);
    assert!(
        result.status.success(),
        "fix violation exit should be normalized\nstderr:\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let after = fs::read_to_string(source).expect("source should be readable after fix case");
    assert_eq!(after, before, "fix benchmark must not mutate source corpus");
}
