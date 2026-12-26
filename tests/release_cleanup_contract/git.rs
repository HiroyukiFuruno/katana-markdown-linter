use std::path::{Path, PathBuf};
use std::process::Command;
// Git hooks export repository-local variables that override current_dir.
// Fixture processes must always target their own repository, never the caller.
pub(super) fn isolated_command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let variables = Command::new("git")
        .args(["rev-parse", "--local-env-vars"])
        .output()
        .expect("Git should enumerate its repository-local environment");
    assert!(variables.status.success());
    let mut command = Command::new(program);
    for variable in String::from_utf8(variables.stdout)
        .expect("Git variable names should be UTF-8")
        .lines()
    {
        command.env_remove(variable);
    }
    command
}

pub(super) fn run_git(directory: &Path, args: &[&str]) {
    let output = isolated_command("git")
        .current_dir(directory)
        .args(args)
        .output()
        .expect("git command should run");
    assert!(
        output.status.success(),
        "git {:?} should succeed, stderr: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(windows)]
pub(super) fn bash_executable() -> PathBuf {
    if let Some(program_files) = std::env::var_os("ProgramFiles") {
        let candidate = PathBuf::from(program_files)
            .join("Git")
            .join("bin")
            .join("bash.exe");
        if candidate.is_file() {
            return candidate;
        }
    }

    PathBuf::from("bash")
}

#[cfg(not(windows))]
pub(super) fn bash_executable() -> PathBuf {
    PathBuf::from("bash")
}
