use super::*;

#[test]
fn ast_linter_coverage_gate_counts_integration_tests() {
    let coverage = read_workspace_file("scripts/ci/coverage.sh");
    let violations = [
        (
            coverage.contains("cargo llvm-cov --no-report --jobs \"$JOBS\" --workspace -q"),
            "scripts/ci/coverage.sh: coverage must run workspace tests, including integration tests",
        ),
        (
            !coverage.contains("--workspace --lib --bins"),
            "scripts/ci/coverage.sh: remove --lib --bins so integration-test coverage is counted",
        ),
        (
            coverage.contains("Running workspace tests with llvm-cov"),
            "scripts/ci/coverage.sh: status text must describe the actual coverage scope",
        ),
    ]
    .into_iter()
    .filter_map(|(ok, message)| (!ok).then_some(message.to_string()))
    .collect();

    assert_no_violations("coverage-gate-integration-tests", violations);
}

#[test]
fn ast_linter_github_action_channel_is_wired() {
    let action = read_workspace_file("action.yml");
    let release_just = read_workspace_file("just/release.just");
    let workflow = read_workspace_file(".github/workflows/test-and-build.yml");
    let preflight = read_workspace_file(".github/workflows/release-preflight.yml");
    let release = read_workspace_file(".github/workflows/release.yml");
    let install = read_workspace_file("scripts/action/install-kml.sh");
    let runner = read_workspace_file("scripts/action/run-kml.sh");
    let required = [
        ("action.yml", &action, "using: composite"),
        ("action.yml", &action, "KML_ACTION_INSTALL_SOURCE"),
        ("action.yml", &action, "scripts/action/install-kml.sh"),
        ("action.yml", &action, "scripts/action/run-kml.sh"),
        (
            "scripts/action/install-kml.sh",
            &install,
            "cargo install katana-markdown-linter",
        ),
        (
            "scripts/action/install-kml.sh",
            &install,
            "cargo install --path",
        ),
        ("scripts/action/install-kml.sh", &install, "kml.exe"),
        (
            "scripts/action/run-kml.sh",
            &runner,
            "append_multiline_args",
        ),
        ("just/release.just", &release_just, "action-smoke:"),
        (
            "just/release.just",
            &release_just,
            "KML_ACTION_INSTALL_SOURCE=path",
        ),
        (
            ".github/workflows/test-and-build.yml",
            &workflow,
            "Run action smoke",
        ),
        (
            ".github/workflows/test-and-build.yml",
            &workflow,
            "branches: [master]",
        ),
        (
            ".github/workflows/release-preflight.yml",
            &preflight,
            "Action smoke",
        ),
        (".github/workflows/release.yml", &release, "Action smoke"),
    ];
    let mut violations: Vec<String> = required
        .iter()
        .filter(|(_, content, required)| !content.contains(*required))
        .map(|(path, _, required)| format!("{path}: missing `{required}`"))
        .collect();

    if workflow.contains("    paths:") || workflow.contains("    paths-ignore:") {
        violations.push("CI must trigger for action.yml and all other changed paths".to_string());
    }

    assert_no_violations("github-action-channel", violations);
}
