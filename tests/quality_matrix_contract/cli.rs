#[path = "../support/workspace.rs"]
mod workspace;
use super::{MatrixCase, MatrixMode};
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};
use workspace::TestDir;

pub(super) fn verify(case: &MatrixCase, config: &Path, input: &[u8], expected: &[u8]) {
    let temp = TestDir::new(&case.id);
    let file = temp.path().join("sample.md");
    let config = path(config);
    let expected_exit = i32::from(!case.remaining_diagnostics.is_empty());
    let fixture = CommandCase {
        id: &case.id,
        file: &file,
        input,
        expected,
    };
    fixture.repeat(
        &[
            "check",
            "--fix",
            "--config",
            config,
            "--output",
            "json",
            path(&file),
        ],
        &["check", "--fix", "--stdin", "--config", config],
        expected_exit,
    );
    if case.mode == MatrixMode::Formatter {
        fixture.repeat(
            &["fmt", "--config", config, path(&file)],
            &["fmt", "--stdin", "--config", config],
            0,
        );
    }
}

struct CommandCase<'a> {
    id: &'a str,
    file: &'a Path,
    input: &'a [u8],
    expected: &'a [u8],
}

impl CommandCase<'_> {
    fn repeat(&self, file_args: &[&str], stdin_args: &[&str], exit: i32) {
        fs::write(self.file, self.input).expect("write original input");
        let mut stdin = self.input.to_vec();
        for pass in 1..=3 {
            let file_output = run_kml(file_args);
            self.check_exit(&file_output, exit, file_args, pass);
            assert_eq!(
                fs::read(self.file).expect("read output"),
                self.expected,
                "{} {file_args:?} pass {pass}",
                self.id
            );
            let output = run_kml_stdin(stdin_args, &stdin);
            self.check_exit(&output, exit, stdin_args, pass);
            assert_eq!(
                output.stdout, self.expected,
                "{} {stdin_args:?} pass {pass}",
                self.id
            );
            stdin = output.stdout;
        }
    }

    fn check_exit(&self, output: &Output, exit: i32, args: &[&str], pass: usize) {
        assert_eq!(
            output.status.code(),
            Some(exit),
            "{} {args:?} pass {pass}: {}",
            self.id,
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn run_kml(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_kml"))
        .args(args)
        .output()
        .expect("kml should start")
}

fn run_kml_stdin(args: &[&str], content: &[u8]) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kml"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("kml should start");
    child
        .stdin
        .as_mut()
        .expect("stdin should be piped")
        .write_all(content)
        .expect("stdin should be written");
    child.wait_with_output().expect("kml should finish")
}

fn path(path: &Path) -> &str {
    path.to_str().expect("temporary path should be UTF-8")
}
