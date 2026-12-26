#[path = "support/workspace.rs"]
mod workspace;
use workspace::TestDir;

use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn run_kml<const N: usize>(args: [&str; N], stdin: Option<&str>) -> std::process::Output {
    let current_dir = std::env::current_dir().expect("current dir should be available");
    run_kml_in(args, stdin, &current_dir)
}

fn run_kml_in<const N: usize>(
    args: [&str; N],
    stdin: Option<&str>,
    current_dir: &Path,
) -> std::process::Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_kml"));
    command.args(args);
    command.current_dir(current_dir);
    if stdin.is_some() {
        command.stdin(Stdio::piped());
    }
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());

    let mut child = command.spawn().expect("kml should start");
    if let Some(input) = stdin {
        child
            .stdin
            .as_mut()
            .expect("stdin should be piped")
            .write_all(input.as_bytes())
            .expect("stdin should be written");
    }
    child.wait_with_output().expect("kml should finish")
}

fn run_kml_in_with_env<const N: usize, const M: usize>(
    args: [&str; N],
    stdin: Option<&str>,
    current_dir: &Path,
    envs: [(&str, &str); M],
) -> std::process::Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_kml"));
    command.args(args);
    command.current_dir(current_dir);
    command.envs(envs);
    if stdin.is_some() {
        command.stdin(Stdio::piped());
    }
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());

    let mut child = command.spawn().expect("kml should start");
    if let Some(input) = stdin {
        child
            .stdin
            .as_mut()
            .expect("stdin should be piped")
            .write_all(input.as_bytes())
            .expect("stdin should be written");
    }
    child.wait_with_output().expect("kml should finish")
}

fn stdout_json(output: &std::process::Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "stdout should be json: {error}\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn file_text(path: &Path) -> String {
    path.display().to_string()
}

fn assert_contains(text: &str, expected: &str) {
    assert!(
        text.contains(expected),
        "expected output to contain {expected:?}\noutput:\n{text}"
    );
}

#[path = "cli_core_contract/writes.rs"]
mod writes;

#[path = "cli_core_contract/usage.rs"]
mod usage;

#[path = "cli_core_contract/configuration.rs"]
mod configuration;
