use ignore::{WalkBuilder, WalkState};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};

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

#[test]
fn ast_linter_repository_standard_rules_are_clean() {
    katana_ast_lint::KatanaAstLint::from_workspace().assert_clean();
}

#[test]
fn ast_linter_test_sources_do_not_contain_lazy_macros() {
    let root = workspace_root();
    let violations = scan_rust_sources(&[root.join("tests")], |path, line_idx, line| {
        let path_normalized = path.to_string_lossy().replace('\\', "/");
        if path_normalized.ends_with("tests/ast_linter.rs")
            || path_normalized.contains("tests/ast_linter/")
        {
            return None;
        }
        let banned = ["todo!(", "unimplemented!(", "dbg!("];
        banned
            .iter()
            .find(|token| line.contains(**token))
            .map(|token| {
                format!(
                    "{}:{}: remove lazy macro `{}` and implement the behavior",
                    path.display(),
                    line_idx + 1,
                    token.trim_end_matches('(')
                )
            })
    });

    assert_no_violations("test-lazy-macros", violations);
}

#[test]
fn ast_linter_parses_rule_doc_fixture() {
    let document = katana_markdown_linter::upstream::UpstreamDocumentService::parse_rule_document(
        r#"# `MD001` - Heading levels should only increment by one level at a time

Tags: `headings`

Aliases: `heading-increment`

Parameters:

- `front_matter_title`: RegExp for matching title in front matter (`string`,
  default `^\s*title\s*[:=]`)
"#,
    )
    .expect("fixture should parse");

    assert_eq!(document.id, "MD001");
    assert_eq!(document.name, "heading-increment");
    assert_eq!(document.properties[0].key, "front_matter_title");
}

#[test]
fn ast_linter_kal_dependency_is_declared() {
    let manifest = read_workspace_file("Cargo.toml");
    let dev_dependencies = manifest
        .split("[dev-dependencies]")
        .nth(1)
        .and_then(|section| section.split("\n[").next())
        .unwrap_or_default();
    let violations = [
        (
            dev_dependencies
                .lines()
                .any(|line| line.trim_start().starts_with("katana-ast-lint =")),
            "Cargo.toml: declare katana-ast-lint in dev-dependencies",
        ),
        (
            manifest.contains("edition = \"2021\""),
            "Cargo.toml: keep this crate edition unchanged while adopting KAL",
        ),
    ]
    .into_iter()
    .filter_map(|(ok, message)| (!ok).then_some(message.to_string()))
    .collect();

    assert_no_violations("kal-dependency", violations);
}

#[test]
fn ast_linter_uses_kal_standard_runner_with_i18n_opt_in() {
    let config = read_workspace_json("kal.json");
    let violations = [
        (
            config["rules"]["i18n"]["enabled"] == Value::Bool(true),
            "kal.json: this repository has an i18n surface, so enable KAL i18n explicitly",
        ),
        (
            !config.to_string().contains("\"enabled\":false"),
            "kal.json: do not disable KAL rules to pass the gate",
        ),
        (
            config["rules"]
                .as_object()
                .is_some_and(|rules| rules.keys().all(|rule| rule == "i18n")),
            "kal.json: keep repository-specific opt-in narrow; do not turn this into a local rule profile",
        ),
    ]
    .into_iter()
    .filter_map(|(ok, message)| (!ok).then_some(message.to_string()))
    .collect();

    assert_no_violations("kal-i18n-opt-in", violations);
}

#[test]
fn ast_linter_kal_replaces_source_lazy_macro_scan() {
    let ast_linter = read_workspace_file("tests/ast_linter.rs");
    let violations = [
        (
            ast_linter.contains("katana_ast_lint::KatanaAstLint::from_workspace().assert_clean();"),
            "tests/ast_linter.rs: use the KAL one-line repository runner",
        ),
        (
            !ast_linter.contains("[root.join(\"src\"), root.join(\"tests\"), root.join(\"build.rs\")]"),
            "tests/ast_linter.rs: remove the old source/build.rs lazy macro scan now covered by KAL",
        ),
    ]
    .into_iter()
    .filter_map(|(ok, message)| (!ok).then_some(message.to_string()))
    .collect();

    assert_no_violations("kal-source-lazy-scan-migration", violations);
}

#[test]
fn ast_linter_cli_directory_walk_uses_parallel_ignore_walker() {
    let required: &[&str] = &[
        "use ignore::{WalkBuilder, WalkState};",
        "WalkBuilder::new(dir)",
        ".build_parallel()",
        ".require_git(false)",
    ];
    // Use scan_rust_sources so this test survives future splits of src/cli.rs into sub-modules.
    // Task 2.2: filter to src/cli* paths only to avoid false-positives from test helpers that
    // also use WalkBuilder.
    let found: Arc<Mutex<BTreeSet<&str>>> = Arc::new(Mutex::new(BTreeSet::new()));
    {
        let found = found.clone();
        scan_rust_sources(
            &[workspace_root().join("src")],
            move |path, _line_idx, line| {
                let path_normalized = path.to_string_lossy().replace('\\', "/");
                if !path_normalized.contains("/cli") {
                    return None;
                }
                for token in required {
                    if line.contains(token) {
                        found.lock().unwrap().insert(token);
                    }
                }
                None
            },
        );
    }
    let found = found.lock().unwrap();
    let violations = required
        .iter()
        .filter(|token| !found.contains(*token))
        .map(|token| format!("src/cli*: missing `{token}`"))
        .collect();

    assert_no_violations("cli-parallel-walker", violations);
}

#[test]
fn ast_linter_fixture_matrix_covers_active_rule_catalog() {
    let matrix = rule_fixture_matrix();
    let matrix_rules = matrix["rules"]
        .as_array()
        .expect("fixture matrix rules should be an array");
    let matrix_ids = matrix_rules
        .iter()
        .filter_map(|rule| rule["rule_id"].as_str())
        .collect::<BTreeSet<_>>();
    let catalog = katana_markdown_linter::RuleCatalogService::rule_catalog();
    let catalog_ids = catalog
        .active_rules()
        .map(|rule| rule.id.as_str())
        .collect::<BTreeSet<_>>();

    let mut violations = Vec::new();
    for missing in catalog_ids.difference(&matrix_ids) {
        violations.push(format!(
            "tests/fixtures/rule-fixture-matrix.json: missing fixture entry for {missing}"
        ));
    }
    for stale in matrix_ids.difference(&catalog_ids) {
        violations.push(format!(
            "tests/fixtures/rule-fixture-matrix.json: stale fixture entry for {stale}"
        ));
    }
    for field in [
        "rule_id",
        "aliases",
        "tags",
        "parameters",
        "fixable",
        "check_pass",
        "check_fail",
        "fix",
        "config_valid",
        "config_invalid",
        "edge",
        "manual_required",
    ] {
        for rule in matrix_rules {
            if rule.get(field).is_none() {
                violations.push(format!(
                    "tests/fixtures/rule-fixture-matrix.json: {} missing `{field}`",
                    rule["rule_id"].as_str().unwrap_or("<unknown>")
                ));
            }
        }
    }

    assert_no_violations("fixture-matrix-coverage", violations);
}

#[test]
fn ast_linter_upstream_drift_gate_is_wired_to_just_and_release_workflows() {
    let quality_just = read_workspace_file("just/quality.just");
    let release = read_workspace_file(".github/workflows/release.yml");
    let preflight = read_workspace_file(".github/workflows/release-preflight.yml");
    let upstream_drift = read_workspace_file("src/upstream/drift.rs");
    let required = [
        (
            "just/quality.just",
            &quality_just,
            "upstream_default_branch_drift_has_no_unknown_items",
        ),
        ("just/quality.just", &quality_just, "-- --ignored"),
        (
            ".github/workflows/release.yml",
            &release,
            "KML_UPSTREAM_MARKDOWNLINT_DOC_DIR",
        ),
        (
            ".github/workflows/release.yml",
            &release,
            "just upstream-drift",
        ),
        (
            ".github/workflows/release-preflight.yml",
            &preflight,
            "KML_UPSTREAM_MARKDOWNLINT_DOC_DIR",
        ),
        (
            ".github/workflows/release-preflight.yml",
            &preflight,
            "just upstream-drift",
        ),
        (
            "src/upstream/drift.rs",
            &upstream_drift,
            "assert_no_unknown_drift",
        ),
        (
            "src/upstream/drift.rs",
            &upstream_drift,
            "known_current_drift_allowlist",
        ),
    ];
    let violations = required
        .iter()
        .filter(|(_, content, required)| !content.contains(*required))
        .map(|(path, _, required)| format!("{path}: missing `{required}`"))
        .collect();

    assert_no_violations("upstream-drift-gate-wiring", violations);
}

#[test]
fn ast_linter_release_workflow_requires_github_verified_signed_tag() {
    let justfile = read_workspace_file("Justfile");
    let release_just = read_workspace_file("just/release.just");
    let workflow = read_workspace_file(".github/workflows/release.yml");
    let verifier = read_workspace_file("scripts/release/verify-tag-verified.sh");
    let tag_guard = read_workspace_file("scripts/release/assert-tag-safe.sh");
    let required = [
        (
            ".github/workflows/release.yml",
            &workflow,
            "Verify release tag is GitHub Verified",
        ),
        (
            ".github/workflows/release.yml",
            &workflow,
            "scripts/release/verify-tag-verified.sh",
        ),
        (".github/workflows/release.yml", &workflow, "--verify-tag"),
        ("Justfile", &justfile, "RELEASE_TAGGER_NAME"),
        ("Justfile", &justfile, "RELEASE_TAGGER_EMAIL"),
        ("just/release.just", &release_just, "GIT_COMMITTER_NAME"),
        (
            "scripts/release/verify-tag-verified.sh",
            &verifier,
            "git cat-file -t",
        ),
        (
            "scripts/release/verify-tag-verified.sh",
            &verifier,
            "git tag -v",
        ),
        (
            "scripts/release/verify-tag-verified.sh",
            &verifier,
            ".verification.verified",
        ),
        (
            "scripts/release/verify-tag-verified.sh",
            &verifier,
            "Use a tagger identity that GitHub can associate with the signing key.",
        ),
        (
            "just/release.just",
            &release_just,
            "scripts/release/assert-tag-safe.sh",
        ),
        (
            "scripts/release/assert-tag-safe.sh",
            &tag_guard,
            "refusing to overwrite a released tag",
        ),
    ];
    let violations = required
        .iter()
        .filter(|(_, content, required)| !content.contains(*required))
        .map(|(path, _, required)| format!("{path}: missing `{required}`"))
        .collect();

    assert_no_violations("release-github-verified-tag", violations);
}

#[test]
fn ast_linter_release_local_ci_parity_and_retry_safety() {
    let release_just = read_workspace_file("just/release.just");
    let dogfood_just = read_workspace_file("just/dogfood.just");
    let mcp_just = read_workspace_file("just/mcp.just");
    let workflow = read_workspace_file(".github/workflows/release.yml");
    let preflight = read_workspace_file(".github/workflows/release-preflight.yml");
    let runbook = read_workspace_file("docs/release-runbook.md");
    let quality = read_workspace_file("docs/quality-gates.md");
    let release_notes = read_workspace_file("scripts/release/release-notes.sh");
    let crate_guard = read_workspace_file("scripts/release/assert-crate-not-published.sh");
    let tag_verifier = read_workspace_file("scripts/release/verify-tag-verified.sh");
    let published_verifier = [
        read_workspace_file("scripts/release/verify-release-published.sh"),
        read_workspace_file("scripts/release/verify-release-common.sh"),
        read_workspace_file("scripts/release/verify-release-assets.sh"),
        read_workspace_file("scripts/release/verify-release-registries.sh"),
        read_workspace_file("scripts/release/verify-release-homebrew.sh"),
    ]
    .join("\n");
    let wrapper_smoke = read_workspace_file("scripts/release/smoke-wrappers.sh");
    let npm_installer = read_workspace_file("wrappers/npm/lib/installer.js");
    let python_installer =
        read_workspace_file("wrappers/python/src/katana_markdown_linter/installer.py");
    let task_ledger_verifier = read_workspace_file("scripts/release/verify-task-ledger.py");
    let release_target_verifier = read_workspace_file("scripts/release/verify-release-target.py");
    let npm_publish_target_verifier =
        read_workspace_file("scripts/release/verify-npm-publish-target.js");
    let release_recovery = read_workspace_file("scripts/release/recover-accidental-release.py");
    let answer_runner = read_workspace_file("scripts/ci/document_answer_fix_runner.py");
    let answer_validator = read_workspace_file("scripts/ci/document_answer_validator.py");
    let required = [
        ("just/release.just", &release_just, "release-target-check:"),
        (
            "just/release.just",
            &release_just,
            "scripts/release/verify-release-target.py",
        ),
        ("just/release.just", &release_just, "release-recovery-plan:"),
        ("just/release.just", &release_just, "release-recover:"),
        (
            "just/release.just",
            &release_just,
            "scripts/release/recover-accidental-release.py",
        ),
        ("just/release.just", &release_just, "release-check: release-target-check fmt-check lint ast-lint schema-check release-test dogfood coverage-blocking examples mcp-build mcp-stdio-smoke mcp-remote-build mcp-remote-smoke mcpb-smoke server-json-validate action-smoke binary-smoke mcp-binary-smoke homebrew-formula-check wrapper-smoke npm-package-check npm-publish-target-check pypi-package-check wrapper-publish-gate homebrew-publish-gate editor-publish-gate document-answer-fix public-confidence editor-extension-check"),
        ("just/release.just", &release_just, "binary-smoke: binary-package"),
        (
            "just/release.just",
            &release_just,
            "homebrew-formula-check: homebrew-formula",
        ),
        ("just/release.just", &release_just, "wrapper-smoke: binary-package mcp-binary-package"),
        ("just/release.just", &release_just, "npm-package-check:"),
        (
            "just/release.just",
            &release_just,
            "scripts/release/verify-npm-package.js",
        ),
        ("just/release.just", &release_just, "npm-publish-target-check:"),
        (
            "just/release.just",
            &release_just,
            "scripts/release/verify-npm-publish-target.js",
        ),
        ("just/release.just", &release_just, "pypi-package-check:"),
        (
            "just/release.just",
            &release_just,
            "scripts/release/verify-pypi-package.py",
        ),
        ("just/dogfood.just", &dogfood_just, "document-answer-fix:"),
        ("just/mcp.just", &mcp_just, "mcp-release-build:"),
        ("just/mcp.just", &mcp_just, "mcp-remote-build:"),
        ("just/mcp.just", &mcp_just, "mcp-remote-smoke:"),
        ("just/mcp.just", &mcp_just, "mcpb-package: mcp-release-build"),
        ("just/mcp.just", &mcp_just, "mcpb-smoke: mcpb-package"),
        ("just/mcp.just", &mcp_just, "server-json-validate: mcp-server-json"),
        ("just/release.just", &release_just, "release-task-ledger-check:"),
        ("just/release.just", &release_just, "release-test:"),
        (
            "just/release.just",
            &release_just,
            "cargo test --all-features --locked",
        ),
        (
            "just/release.just",
            &release_just,
            "scripts/release/assert-crate-not-published.sh",
        ),
        (
            "just/release.just",
            &release_just,
            "scripts/release/verify-task-ledger.py",
        ),
        ("just/release.just", &release_just, "release-verify:"),
        (
            "just/release.just",
            &release_just,
            "scripts/release/verify-release-published.sh",
        ),
        ("just/release.just", &release_just, "publish_npm_wrapper=true"),
        ("just/release.just", &release_just, "publish_pypi_wrapper=true"),
        (".github/workflows/release.yml", &workflow, "run: just schema-check"),
        (".github/workflows/release.yml", &workflow, "run: just lint"),
        (".github/workflows/release.yml", &workflow, "run: just examples"),
        (".github/workflows/release.yml", &workflow, "run: just mcp-build"),
        (".github/workflows/release.yml", &workflow, "run: just mcp-remote-smoke"),
        (".github/workflows/release.yml", &workflow, "MCPB smoke"),
        (".github/workflows/release.yml", &workflow, "MCP Registry metadata"),
        (
            ".github/workflows/release.yml",
            &workflow,
            "run: just document-answer-fix",
        ),
        (".github/workflows/release.yml", &workflow, "Binary artifact (${{ matrix.target }})"),
        (".github/workflows/release.yml", &workflow, "macos-15-intel"),
        (".github/workflows/release.yml", &workflow, "Generate Homebrew formula"),
        (".github/workflows/release.yml", &workflow, "Publish npm wrapper"),
        (".github/workflows/release.yml", &workflow, "node-version: \"26\""),
        (
            ".github/workflows/release.yml",
            &workflow,
            "Verify npm trusted publishing context",
        ),
        (
            ".github/workflows/release.yml",
            &workflow,
            "run: just npm-package-check",
        ),
        (
            ".github/workflows/release.yml",
            &workflow,
            "Verify npm publish target",
        ),
        (
            ".github/workflows/release.yml",
            &workflow,
            "run: just npm-publish-target-check",
        ),
        (
            ".github/workflows/release.yml",
            &workflow,
            "run: just pypi-package-check",
        ),
        (
            ".github/workflows/release.yml",
            &workflow,
            "inputs.publish_npm_wrapper == true",
        ),
        (
            ".github/workflows/release.yml",
            &workflow,
            "inputs.publish_pypi_wrapper == true",
        ),
        (
            ".github/workflows/release.yml",
            &workflow,
            "npm publish --tag latest --access public --provenance",
        ),
        (".github/workflows/release.yml", &workflow, "Publish PyPI wrapper"),
        (".github/workflows/release.yml", &workflow, "environment: pypi"),
        (
            ".github/workflows/release.yml",
            &workflow,
            "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3",
        ),
        (".github/workflows/release.yml", &workflow, "Publish MCP Registry metadata"),
        (".github/workflows/release.yml", &workflow, "mcp-publisher login github-oidc"),
        (".github/workflows/release.yml", &workflow, "schema_asset=\"markdownlint.schema.${TAG}.json\""),
        (".github/workflows/release.yml", &workflow, "cp \"schema/markdownlint.schema.json\" \"$schema_asset\""),
        (".github/workflows/release.yml", &workflow, "\"$schema_asset\""),
        (".github/workflows/release.yml", &workflow, "gh release upload \"$TAG\" \"$PACKAGE_PATH\" \"$CHECKSUM_PATH\" \"$MCPB_PATH\" \"$MCPB_CHECKSUM_PATH\" \"$SERVER_JSON_PATH\" \"$schema_asset\" \"${binary_assets[@]}\" --clobber"),
        (".github/workflows/release.yml", &workflow, "scripts/release/assert-crate-not-published.sh"),
        (".github/workflows/release.yml", &workflow, "--title \"$TAG\""),
        (".github/workflows/release.yml", &workflow, "Release target check"),
        (".github/workflows/release.yml", &workflow, "GH_TOKEN: ${{ github.token }}"),
        (".github/workflows/release.yml", &workflow, "just VERSION=\"${{ steps.version.outputs.version }}\" release-target-check"),
        (".github/workflows/release-preflight.yml", &preflight, "Release target check"),
        (".github/workflows/release-preflight.yml", &preflight, "permissions:"),
        (".github/workflows/release-preflight.yml", &preflight, "contents: read"),
        (".github/workflows/release-preflight.yml", &preflight, "GH_TOKEN: ${{ github.token }}"),
        (".github/workflows/release-preflight.yml", &preflight, "startsWith(github.head_ref, 'release/v')"),
        (".github/workflows/release-preflight.yml", &preflight, "just VERSION=\"${{ steps.version.outputs.version }}\" release-target-check"),
        (".github/workflows/release-preflight.yml", &preflight, "run: just schema-check"),
        (".github/workflows/release-preflight.yml", &preflight, "run: just lint"),
        (".github/workflows/release-preflight.yml", &preflight, "run: just examples"),
        (".github/workflows/release-preflight.yml", &preflight, "run: just mcp-build"),
        (".github/workflows/release-preflight.yml", &preflight, "run: just mcp-remote-smoke"),
        (".github/workflows/release-preflight.yml", &preflight, "MCPB smoke"),
        (".github/workflows/release-preflight.yml", &preflight, "MCP Registry metadata"),
        (".github/workflows/release-preflight.yml", &preflight, "run: just document-answer-fix"),
        (".github/workflows/release-preflight.yml", &preflight, "run: just binary-smoke"),
        (".github/workflows/release-preflight.yml", &preflight, "run: just homebrew-formula-check"),
        (".github/workflows/release-preflight.yml", &preflight, "run: just wrapper-smoke"),
        (".github/workflows/release-preflight.yml", &preflight, "run: just npm-package-check"),
        (".github/workflows/release-preflight.yml", &preflight, "run: just pypi-package-check"),
        ("scripts/ci/document_answer_fix_runner.py", &answer_runner, "AnswerValidationRunner"),
        (
            "scripts/ci/document_answer_validator.py",
            &answer_validator,
            "answer_diagnostics",
        ),
        (
            "scripts/ci/document_answer_validator.py",
            &answer_validator,
            "answer fixture changes when fixed again",
        ),
        (
            "docs/release-runbook.md",
            &runbook,
            "just VERSION=vX.Y.Z release-verify",
        ),
        (
            "docs/release-runbook.md",
            &runbook,
            "just VERSION=vX.Y.Z release-target-check",
        ),
        (
            "docs/release-runbook.md",
            &runbook,
            "just BAD_VERSION=v0.18.7 release-recovery-plan",
        ),
        (
            "docs/release-runbook.md",
            &runbook,
            "KML_RELEASE_RECOVERY_CONFIRM=v0.18.7 just BAD_VERSION=v0.18.7 release-recover",
        ),
        ("docs/release-runbook.md", &runbook, "release target follows the published stable release line"),
        (
            "docs/release-runbook.md",
            &runbook,
            "just VERSION=vX.Y.Z mcpb-smoke",
        ),
        (
            "docs/release-runbook.md",
            &runbook,
            "just VERSION=vX.Y.Z binary-smoke",
        ),
        (
            "docs/release-runbook.md",
            &runbook,
            "just VERSION=vX.Y.Z homebrew-formula-check",
        ),
        ("docs/release-runbook.md", &runbook, "mcp-publisher login github-oidc"),
        ("docs/release-runbook.md", &runbook, "Do not rewrite a tag unless no GitHub Release exists"),
        ("docs/quality-gates.md", &quality, "release retry helpers must refuse remote tag overwrites"),
        ("docs/quality-gates.md", &quality, "already exists on crates.io"),
        ("scripts/release/release-notes.sh", &release_notes, "CHANGELOG.md is missing a non-empty section"),
        ("scripts/release/assert-crate-not-published.sh", &crate_guard, "Bump Cargo.toml before dispatching"),
        ("scripts/release/verify-release-published.sh", &published_verifier, "assert_equal \"GitHub Release title\""),
        ("scripts/release/verify-tag-verified.sh", &tag_verifier, "git fetch --quiet origin \"refs/tags/${TAG}:refs/tags/${TAG}\""),
        ("scripts/release/verify-release-published.sh", &published_verifier, "release_asset_exists"),
        ("scripts/release/smoke-wrappers.sh", &wrapper_smoke, "reused an unversioned stale cache"),
        ("wrappers/npm/lib/installer.js", &npm_installer, "this.role.executable"),
        ("wrappers/python/src/katana_markdown_linter/installer.py", &python_installer, "self.role.executable"),
        ("scripts/release/verify-release-published.sh", &published_verifier, "github_release_title="),
        ("scripts/release/verify-release-published.sh", &published_verifier, "github_release_target="),
        ("scripts/release/verify-release-published.sh", &published_verifier, "GitHub Release is missing ${label} archive"),
        ("scripts/release/verify-release-published.sh", &published_verifier, "crates_io_version="),
        ("scripts/release/verify-release-published.sh", &published_verifier, "npm_registry_version="),
        ("scripts/release/verify-release-published.sh", &published_verifier, "pypi_registry_version="),
        ("scripts/release/verify-release-published.sh", &published_verifier, "npm_wrapper_version="),
        ("scripts/release/verify-release-published.sh", &published_verifier, "pypi_wrapper_version="),
        ("scripts/release/verify-release-published.sh", &published_verifier, "homebrew_formula_path="),
        ("scripts/release/verify-task-ledger.py", &task_ledger_verifier, "Verify that the OpenSpec task ledger is release-ready."),
        ("scripts/release/verify-task-ledger.py", &task_ledger_verifier, "Release task ledger is not ready"),
        ("scripts/release/verify-task-ledger.py", &task_ledger_verifier, "品質評価スコア table is missing a 合計 row"),
        ("scripts/release/verify-release-target.py", &release_target_verifier, "a new minor line must start"),
        ("scripts/release/verify-release-target.py", &release_target_verifier, "KML_RELEASE_ALLOW_VERSION_LINE_OVERRIDE"),
        ("scripts/release/verify-release-target.py", &release_target_verifier, "api.github.com/repos"),
        ("scripts/release/verify-release-target.py", &release_target_verifier, "prerelease"),
        ("scripts/release/verify-release-target.py", &release_target_verifier, "draft"),
        ("scripts/release/verify-npm-publish-target.js", &npm_publish_target_verifier, "Unpublished on"),
        ("scripts/release/verify-npm-publish-target.js", &npm_publish_target_verifier, "is already published on npm"),
        ("scripts/release/recover-accidental-release.py", &release_recovery, "KML_RELEASE_RECOVERY_CONFIRM"),
        ("scripts/release/recover-accidental-release.py", &release_recovery, "\"dist-tag\""),
        ("scripts/release/recover-accidental-release.py", &release_recovery, "Yank PyPI release"),
    ];
    let violations = required
        .iter()
        .filter(|(_, content, required)| !content.contains(*required))
        .map(|(path, _, required)| format!("{path}: missing `{required}`"))
        .collect();

    assert_no_violations("release-local-ci-parity-and-retry-safety", violations);
}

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

#[test]
fn ast_linter_readme_rule_map_matches_public_catalog() {
    let readme = read_workspace_file("README.md");
    let mut violations = Vec::new();

    if !readme.contains("## Rule Map") {
        violations.push("README.md: missing `## Rule Map`".to_string());
    }
    if !readme.contains("| Rule | Check | Fix (safe) | Fix (unsafe) |") {
        violations.push("README.md: missing rule map state columns".to_string());
    }

    let fixture_matrix: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/rule-fixture-matrix.json"))
            .expect("fixture matrix should parse");
    let rules = fixture_matrix["rules"]
        .as_array()
        .expect("fixture matrix rules should be an array");

    let active_rules = katana_markdown_linter::RuleCatalogService::available_rules();
    let active_rule_ids = active_rules
        .iter()
        .map(|rule| rule.id.as_str())
        .collect::<BTreeSet<_>>();

    for rule in &active_rules {
        let safe_fix = rule_map_safe_fix_status(rules, rule.id.as_str());
        let unsafe_fix = rule_map_unsafe_fix_status(rules, rule.id.as_str());
        let row = format!(
            "| `{}` | Implemented | {} | {} |",
            rule.id, safe_fix, unsafe_fix
        );
        if !readme.contains(&row) {
            violations.push(format!("README.md: missing rule map row `{row}`"));
        }
    }

    let max_rule_number = active_rule_ids
        .iter()
        .filter_map(|rule_id| rule_id.strip_prefix("MD")?.parse::<u16>().ok())
        .max()
        .expect("active rules should contain MD-prefixed rule IDs");
    for number in 1..=max_rule_number {
        let rule_id = format!("MD{number:03}");
        if active_rule_ids.contains(rule_id.as_str()) {
            continue;
        }
        let row = format!("| `{rule_id}` | Deleted | - | - |");
        if !readme.contains(&row) {
            violations.push(format!("README.md: missing deleted rule gap row `{row}`"));
        }
    }

    assert_no_violations("readme-rule-map", violations);
}

fn rule_map_safe_fix_status(rules: &[Value], rule_id: &str) -> &'static str {
    let has_safe_fix = rules
        .iter()
        .find(|entry| entry["rule_id"].as_str() == Some(rule_id))
        .and_then(|entry| entry["fix"].as_array())
        .is_some_and(|fixes| !fixes.is_empty());

    if rule_id == "MD056" {
        "Implemented (pads short rows; overflow rows remain diagnostic-only)"
    } else if has_safe_fix {
        "Implemented subset"
    } else {
        "Diagnostic only"
    }
}

fn rule_map_unsafe_fix_status(rules: &[Value], rule_id: &str) -> &'static str {
    let has_unsafe_fix = rules
        .iter()
        .find(|entry| entry["rule_id"].as_str() == Some(rule_id))
        .and_then(|entry| entry.get("unsafe_fix"))
        .and_then(Value::as_array)
        .is_some_and(|fixes| !fixes.is_empty());

    let has_safe_fix = rules
        .iter()
        .find(|entry| entry["rule_id"].as_str() == Some(rule_id))
        .and_then(|entry| entry["fix"].as_array())
        .is_some_and(|fixes| !fixes.is_empty());

    if has_unsafe_fix {
        "Implemented subset"
    } else if has_safe_fix {
        "Not applicable"
    } else if has_manual_required_reason(rules, rule_id) {
        "Manual intent required"
    } else {
        "Needs triage"
    }
}

fn has_manual_required_reason(rules: &[Value], rule_id: &str) -> bool {
    rules
        .iter()
        .find(|entry| entry["rule_id"].as_str() == Some(rule_id))
        .and_then(|entry| entry["manual_required"].as_array())
        .is_some_and(|reasons| !reasons.is_empty())
}

#[test]
fn ast_linter_markdown_rule_catalog_has_unique_rule_ids() {
    let rules = katana_markdown_linter::RuleCatalogService::rule_catalog();
    let mut seen = std::collections::BTreeSet::new();
    let duplicates = rules
        .active_rules()
        .filter_map(|entry| {
            if seen.insert(entry.id.as_str()) {
                None
            } else {
                Some(format!("{}: duplicate markdown rule id", entry.id))
            }
        })
        .collect();

    assert_no_violations("markdown-rule-ids", duplicates);
}

#[test]
fn ast_linter_public_api_surface_is_explicit() {
    let lib = read_workspace_file("src/lib.rs");
    let linter_core = read_workspace_file("src/linter/core.rs");
    let linter_catalog = read_workspace_file("src/linter/catalog.rs");
    let formatter = read_workspace_file("src/formatter.rs");
    let i18n = read_workspace_file("src/i18n.rs");
    let required = [
        (&linter_core, "pub struct MarkdownLinter;"),
        (&linter_core, "pub fn lint(content: &str, options: &LintOptions)"),
        (&linter_core, "pub fn fix(content: &str, options: &LintOptions)"),
        (&linter_core, "pub fn fix_with_results(content: &str, results: &[LintResult])"),
        (&linter_catalog, "pub struct RuleCatalogService;"),
        (&linter_catalog, "pub fn available_rules() -> Vec<RuleMeta>"),
        (
            &linter_catalog,
            "pub fn localized_available_rules(language_code: &str) -> Vec<RuleMeta>",
        ),
        (&linter_catalog, "pub fn implemented_rules() -> Vec<RuleMeta>"),
        (&linter_catalog, "pub fn missing_rules() -> Vec<RuleMeta>"),
        (&linter_catalog, "pub fn rule_catalog() -> catalog::RuleCatalog"),
        (&formatter, "pub struct MarkdownFormatter;"),
        (&formatter, "pub fn format_markdown("),
        (&formatter, "pub fn layout_lint_options() -> LintOptions"),
        (&i18n, "pub struct I18nRuleDescriptionService;"),
        (&i18n, "pub fn localized_rule_description("),
        (&lib, "pub use config::{ConfigError, ConfigErrorKind, ConfigLoader, MarkdownLintConfig};"),
        (&lib, "pub use i18n::{"),
        (&lib, "Locale, LocaleError, LocaleService"),
        (&lib, "LocalizedDiagnostic"),
        (&lib, "Fix, FixDetail, FixResult, FixSafety, LintOptions, LintResult, Range, RuleConfig, RuleMeta,"),
    ];
    let mut violations = required
        .iter()
        .filter(|(content, required)| !content.contains(*required))
        .map(|(_, required)| format!("public API surface missing `{required}`"))
        .collect::<Vec<_>>();

    let catalog = katana_markdown_linter::RuleCatalogService::rule_catalog();
    if !catalog.active_rules().any(|rule| rule.id == "MD001") {
        violations.push("rule catalog: missing MD001 active rule".to_string());
    }
    if !catalog.active_rules().any(|rule| rule.id == "MD060") {
        violations.push("rule catalog: missing MD060 active rule".to_string());
    }
    if !katana_markdown_linter::RuleCatalogService::missing_rules().is_empty() {
        violations
            .push("public API: missing_rules must stay empty after full rule parity".to_string());
    }

    assert_no_violations("public-api-surface", violations);
}

#[test]
fn ast_linter_i18n_translation_coverage_is_complete_for_supported_locales() {
    let mut violations = Vec::new();
    for locale in katana_markdown_linter::LocaleService::supported_locales() {
        if katana_markdown_linter::i18n::MessageCatalog::catalog_keys(
            katana_markdown_linter::Locale::En,
        ) != katana_markdown_linter::i18n::MessageCatalog::catalog_keys(*locale)
        {
            violations.push(format!(
                "i18n: catalog key set differs for {}",
                locale.code()
            ));
        }
    }

    for rule in katana_markdown_linter::RuleCatalogService::available_rules() {
        for locale in katana_markdown_linter::LocaleService::supported_locales() {
            if *locale == katana_markdown_linter::Locale::En {
                continue;
            }
            if !katana_markdown_linter::I18nRuleDescriptionService::has_rule_description_translation(
                &rule.id, *locale,
            ) {
                violations.push(format!(
                    "i18n: missing {} rule description for {}",
                    locale.code(),
                    rule.id
                ));
            }
            let localized = rule.localized_description(locale.code());
            if localized == rule.description {
                violations.push(format!(
                    "i18n: {} rule description is an English copy for {}",
                    locale.code(),
                    rule.id
                ));
            }
        }
    }

    assert_no_violations("i18n-translation-coverage", violations);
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

fn scan_rust_sources<F>(roots: &[PathBuf], lint: F) -> Vec<String>
where
    F: Fn(&Path, usize, &str) -> Option<String> + Send + Sync,
{
    let (tx, rx) = mpsc::channel();

    for root in roots {
        let walker = WalkBuilder::new(root)
            .hidden(false)
            .ignore(true)
            .git_ignore(true)
            .git_global(true)
            .git_exclude(true)
            .require_git(false)
            .build_parallel();

        walker.run(|| {
            let tx = tx.clone();
            let lint = &lint;
            Box::new(move |entry| {
                if let Ok(entry) = entry {
                    let path = entry.path();
                    if path.is_file() && path.extension().and_then(|ext| ext.to_str()) == Some("rs")
                    {
                        let Ok(content) = std::fs::read_to_string(path) else {
                            return WalkState::Continue;
                        };
                        for (line_idx, line) in content.lines().enumerate() {
                            if let Some(violation) = lint(path, line_idx, line) {
                                let _ = tx.send(violation);
                            }
                        }
                    }
                }
                WalkState::Continue
            })
        });
    }

    drop(tx);
    let mut violations = rx.into_iter().collect::<Vec<_>>();
    violations.sort();
    violations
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
