use super::*;

#[test]
fn bare_command_prints_usage_without_linting_workspace() {
    let dir = TestDir::new("bare-command-help");
    let output = run_kml_in([], None, dir.path());

    assert!(
        output.status.success(),
        "bare command should exit successfully\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_contains(&stdout, "Usage: kml <command> [options] [paths...]");
    assert_contains(&stdout, "Commands:");
    assert_contains(&stdout, "check");
}

#[test]
fn help_commands_print_usage_without_linting_workspace() {
    for argument in ["--help", "-h", "help"] {
        let dir = TestDir::new("help-command");
        let output = run_kml_in([argument], None, dir.path());

        assert!(
            output.status.success(),
            "{argument} should exit successfully\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");

        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_contains(&stdout, "Usage: kml <command> [options] [paths...]");
        assert_contains(&stdout, "Commands:");
        assert_contains(&stdout, "check");
        assert_contains(&stdout, "version");
    }
}

#[test]
fn check_help_documents_unsafe_fix_opt_in() {
    let dir = TestDir::new("check-help-unsafe-fix");
    let output = run_kml_in(["check", "--help"], None, dir.path());

    assert!(
        output.status.success(),
        "check --help should exit successfully\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_contains(&stdout, "--unsafe --yes");
    assert_contains(&stdout, "Allow unsafe fixes when used with --fix.");
}

#[test]
fn command_help_flags_print_command_usage() {
    for command_name in [
        "check",
        "fix",
        "fmt",
        "rule",
        "config",
        "init-config",
        "lsp",
        "version",
    ] {
        for help_flag in ["--help", "-h"] {
            let dir = TestDir::new("command-help");
            let output = run_kml_in([command_name, help_flag], None, dir.path());

            assert!(
                output.status.success(),
                "{command_name} {help_flag} should exit successfully\nstdout:\n{}\nstderr:\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(String::from_utf8_lossy(&output.stderr), "");

            let stdout = String::from_utf8_lossy(&output.stdout);
            assert_contains(&stdout, &format!("Usage: kml {command_name}"));
        }
    }
}

#[test]
fn help_uses_explicit_or_environment_japanese_locale() {
    let explicit_dir = TestDir::new("explicit-japanese-help");
    let explicit = run_kml_in(["--locale", "ja", "help"], None, explicit_dir.path());

    assert!(
        explicit.status.success(),
        "explicit Japanese help should exit successfully\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&explicit.stdout),
        String::from_utf8_lossy(&explicit.stderr)
    );
    let stdout = String::from_utf8_lossy(&explicit.stdout);
    assert_contains(&stdout, "使い方: kml <command> [options] [paths...]");
    assert_contains(&stdout, "--locale <locale>, -l");
    assert_contains(&stdout, "診断・ヘルプの表示言語を指定します");

    let english_dir = TestDir::new("english-help-locale-option");
    let english = run_kml_in(["help"], None, english_dir.path());

    assert!(
        english.status.success(),
        "English help should exit successfully\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&english.stdout),
        String::from_utf8_lossy(&english.stderr)
    );
    let stdout = String::from_utf8_lossy(&english.stdout);
    assert_contains(&stdout, "--locale <locale>, -l");
    assert_contains(&stdout, "Use localized output and help text.");

    let env_dir = TestDir::new("environment-japanese-help");
    let environment = run_kml_in_with_env(
        ["check", "--help"],
        None,
        env_dir.path(),
        [("LC_ALL", "ja_JP.UTF-8"), ("LANG", "ja_JP.UTF-8")],
    );

    assert!(
        environment.status.success(),
        "environment Japanese help should exit successfully\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&environment.stdout),
        String::from_utf8_lossy(&environment.stderr)
    );
    let stdout = String::from_utf8_lossy(&environment.stdout);
    assert_contains(&stdout, "使い方: kml check [options] [paths...]");
    assert_contains(&stdout, "--locale <locale>, -l");
    assert_contains(&stdout, "診断・ヘルプの表示言語を指定します");
}

#[test]
fn version_aliases_print_package_version() {
    for argument in ["version", "--version", "-V", "-v"] {
        let dir = TestDir::new("version-command");
        let output = run_kml_in([argument], None, dir.path());

        assert!(
            output.status.success(),
            "{argument} should exit successfully\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");

        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(stdout.trim(), env!("CARGO_PKG_VERSION"));
    }
}
