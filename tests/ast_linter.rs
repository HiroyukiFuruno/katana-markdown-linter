use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
#[path = "support/sources.rs"]
mod sources;

#[path = "ast_linter/documentation_language_guard.rs"]
mod documentation_language_guard;
#[path = "ast_linter/i18n_guard.rs"]
mod i18n_guard;
#[path = "ast_linter/length_gate.rs"]
mod length_gate;
#[path = "ast_linter/open_spec_command_portability_guard.rs"]
mod open_spec_command_portability_guard;
#[path = "ast_linter/workflow_portability_guard.rs"]
mod workflow_portability_guard;

#[path = "ast_linter/catalog.rs"]
mod catalog;
#[path = "ast_linter/ci_channels.rs"]
mod ci_channels;
#[path = "ast_linter/public_api.rs"]
mod public_api;
#[path = "ast_linter/publication.rs"]
mod publication;
#[path = "ast_linter/release_parity.rs"]
mod release_parity;
#[path = "ast_linter/repository.rs"]
mod repository;
#[path = "ast_linter/rule_map.rs"]
mod rule_map;
#[path = "ast_linter/upstream_and_signing.rs"]
mod upstream_and_signing;
#[test]
fn ast_linter_repository_standard_rules_are_clean() {
    katana_ast_lint::KatanaAstLint::from_workspace().assert_clean();
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read_workspace_file(path: &str) -> String {
    std::fs::read_to_string(workspace_root().join(path)).expect("workspace file should be readable")
}

fn read_workspace_json(path: &str) -> Value {
    serde_json::from_str(&read_workspace_file(path)).expect("workspace JSON should be valid")
}

fn workflow_section<'a>(workflow: &'a str, start: &str, end_markers: &[&str]) -> &'a str {
    let start_index = workflow
        .find(start)
        .unwrap_or_else(|| panic!("workflow section should exist: {start}"));
    let tail = &workflow[start_index..];
    let end_index = end_markers
        .iter()
        .filter_map(|marker| tail.find(marker))
        .min()
        .unwrap_or(tail.len());

    &tail[..end_index]
}

fn rule_fixture_matrix() -> Value {
    serde_json::from_str(&read_workspace_file(
        "tests/fixtures/rule-fixture-matrix.json",
    ))
    .expect("fixture matrix should be valid json")
}

fn scan_rust_sources(
    roots: &[PathBuf],
    mut lint: impl FnMut(&Path, usize, &str) -> Option<String>,
) -> Vec<String> {
    let mut failures = Vec::new();
    for root in roots {
        sources::inspect_rust(root, &mut |path, source| {
            failures.extend(
                source
                    .lines()
                    .enumerate()
                    .filter_map(|(idx, line)| lint(path, idx, line)),
            );
        });
    }
    failures.sort();
    failures
}
fn assert_no_violations(name: &str, violations: Vec<String>) {
    if violations.is_empty() {
        return;
    }

    panic!(
        "{name} failed with {} violation(s):\n{}",
        violations.len(),
        violations.join("\n")
    );
}
