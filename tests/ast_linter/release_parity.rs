use super::*;

#[path = "release_parity/actions.rs"]
mod actions;
#[path = "release_parity/delivery.rs"]
mod delivery;
#[path = "release_parity/local.rs"]
mod local;

#[test]
fn ast_linter_release_local_ci_parity_and_retry_safety() {
    let mut violations = Vec::new();
    local::verify(&mut violations);
    actions::verify(&mut violations);
    delivery::verify(&mut violations);
    assert_no_violations("release-local-ci-parity-and-retry-safety", violations);
}

fn require(violations: &mut Vec<String>, paths: &[&str], tokens: &[&str]) {
    let content = paths
        .iter()
        .map(|path| read_workspace_file(path))
        .collect::<Vec<_>>()
        .join("\n");
    for token in tokens {
        if !content.contains(token) {
            violations.push(format!("{}: missing `{token}`", paths.join(", ")));
        }
    }
}
