#[path = "support/workspace.rs"]
mod workspace;
use workspace::TestDir;

use katana_markdown_linter::{ConfigErrorKind, MarkdownLintConfig};
use serde_json::json;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

#[test]
fn cli_fmt_uses_resolved_layout_config_for_file_and_stdin() {
    let dir = TestDir::new("formatter");
    let file = dir.path().join("four-space-list.md");
    let config = dir.path().join(".markdownlint.json");
    let input = "- parent\n    - child\n";
    fs::write(&file, input).expect("input should be written");
    fs::write(
        &config,
        r#"{"default":false,"MD007":{"enabled":true,"indent":4}}"#,
    )
    .expect("config should be written");

    let file_fmt = run_kml(&[
        "fmt",
        "--output",
        "json",
        "--config",
        &path(&config),
        &path(&file),
    ]);
    assert_eq!(file_fmt.status.code(), Some(0), "{}", stderr(&file_fmt));
    assert_eq!(fs::read_to_string(&file).unwrap(), input);

    let check = run_kml(&[
        "check",
        "--output",
        "json",
        "--config",
        &path(&config),
        &path(&file),
    ]);
    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));

    let stdin_fmt = run_kml_with_stdin(
        &[
            "fmt",
            "--stdin",
            "--output",
            "json",
            "--config",
            &path(&config),
        ],
        input,
    );
    assert_eq!(stdin_fmt.status.code(), Some(0), "{}", stderr(&stdin_fmt));
    assert_eq!(String::from_utf8(stdin_fmt.stdout).unwrap(), input);
}

#[test]
fn cli_fmt_discovers_config_and_honors_disabled_layout_and_non_layout_exclusion() {
    let dir = TestDir::new("formatter");
    let file = dir.path().join("two-space-list.md");
    let config = dir.path().join(".markdownlint.json");
    let input = "- parent\n  - child\n";
    fs::write(&file, input).expect("input should be written");
    fs::write(
        &config,
        r#"{"default":true,"MD007":{"enabled":false,"indent":4},"MD018":{"enabled":true}}"#,
    )
    .expect("config should be written");

    let discovered_fmt = run_kml(&["fmt", "--output", "json", &path(&file)]);
    assert_eq!(
        discovered_fmt.status.code(),
        Some(0),
        "{}",
        stderr(&discovered_fmt)
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), input);

    let non_layout = dir.path().join("non-layout.md");
    fs::write(&non_layout, "#Title\n").expect("non-layout input should be written");
    let non_layout_fmt = run_kml(&["fmt", "--output", "json", &path(&non_layout)]);
    assert_eq!(
        non_layout_fmt.status.code(),
        Some(0),
        "{}",
        stderr(&non_layout_fmt)
    );
    assert_eq!(fs::read_to_string(&non_layout).unwrap(), "#Title\n");
}

fn run_kml(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_kml"))
        .args(args)
        .output()
        .expect("kml should start")
}

fn run_kml_with_stdin(args: &[&str], input: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kml"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("kml should start");
    use std::io::Write;
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn path(path: &Path) -> String {
    path.display().to_string()
}

#[path = "formatter_config_contract/schema.rs"]
mod schema;

#[path = "formatter_config_contract/failures.rs"]
mod failures;
