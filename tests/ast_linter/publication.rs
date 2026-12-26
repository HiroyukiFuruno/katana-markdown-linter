use super::*;

#[test]
fn ast_linter_npm_wrapper_publish_is_tokenless() {
    let workflow = read_workspace_file(".github/workflows/release.yml");
    let violations = ["NPM_TOKEN", "NODE_AUTH_TOKEN"]
        .into_iter()
        .filter(|forbidden| workflow.contains(forbidden))
        .map(|forbidden| {
            format!(".github/workflows/release.yml: remove `{forbidden}` from npm wrapper publish")
        })
        .collect();

    assert_no_violations("npm-wrapper-tokenless-publish", violations);
}

#[test]
fn ast_linter_release_pr_merge_enables_release_publication_path() {
    let workflow = read_workspace_file(".github/workflows/release.yml");
    let required_release_pr_conditions = [
        "github.event_name == 'pull_request'",
        "github.event.pull_request.merged == true",
        "github.event.pull_request.head.repo.full_name == github.repository",
        "startsWith(github.event.pull_request.head.ref, 'release/v')",
    ];
    let sections = [
        (
            "npm publish target check",
            workflow_section(
                &workflow,
                "      - name: npm publish target check",
                &["\n      - name: PyPI package check"],
            ),
        ),
        (
            "Create or update GitHub Release",
            workflow_section(
                &workflow,
                "      - name: Create or update GitHub Release",
                &["\n      - name: Update Homebrew tap"],
            ),
        ),
        (
            "Update Homebrew tap",
            workflow_section(
                &workflow,
                "      - name: Update Homebrew tap",
                &["\n      - name: Publish MCP Registry metadata"],
            ),
        ),
        (
            "Publish MCP Registry metadata",
            workflow_section(
                &workflow,
                "      - name: Publish MCP Registry metadata",
                &["\n      - name: Publish crate"],
            ),
        ),
        (
            "Publish crate",
            workflow_section(
                &workflow,
                "      - name: Publish crate",
                &["\n  publish-npm-wrapper:"],
            ),
        ),
        (
            "publish-npm-wrapper",
            workflow_section(
                &workflow,
                "  publish-npm-wrapper:",
                &["\n  publish-pypi-wrapper:"],
            ),
        ),
        (
            "publish-pypi-wrapper",
            workflow_section(&workflow, "  publish-pypi-wrapper:", &[]),
        ),
    ];
    let violations = sections
        .iter()
        .flat_map(|(label, section)| {
            required_release_pr_conditions
                .iter()
                .filter(move |condition| !section.contains(**condition))
                .map(move |condition| {
                    format!(".github/workflows/release.yml: {label} missing `{condition}`")
                })
        })
        .collect();

    assert_no_violations("release-pr-merge-publication-path", violations);
}
