use super::require;

pub(super) fn verify(failures: &mut Vec<String>) {
    require(
        failures,
        &["docs/release-runbook.md"],
        &[
            "just VERSION=vX.Y.Z release-verify",
            "just VERSION=vX.Y.Z release-target-check",
            "just BAD_VERSION=v0.18.7 release-recovery-plan",
            "KML_RELEASE_RECOVERY_CONFIRM=v0.18.7 just BAD_VERSION=v0.18.7 release-recover",
            "release target follows the published stable release line",
            "just VERSION=vX.Y.Z mcpb-smoke",
            "just VERSION=vX.Y.Z binary-smoke",
            "just VERSION=vX.Y.Z homebrew-formula-check",
            "mcp-publisher login github-oidc",
            "Do not rewrite a tag unless no GitHub Release exists",
        ],
    );
    require(
        failures,
        &["docs/quality-gates.md"],
        &[
            "release retry helpers must refuse remote tag overwrites",
            "already exists on crates.io",
        ],
    );
    require(
        failures,
        &["scripts/release/release-notes.sh"],
        &["CHANGELOG.md is missing a non-empty section"],
    );
    require(
        failures,
        &["scripts/release/assert-crate-not-published.sh"],
        &["Bump Cargo.toml before dispatching"],
    );
    require(
        failures,
        &[
            "scripts/release/verify-release-published.sh",
            "scripts/release/verify-release-common.sh",
            "scripts/release/verify-release-assets.sh",
            "scripts/release/verify-release-registries.sh",
            "scripts/release/verify-release-homebrew.sh",
        ],
        &[
            "assert_equal \"GitHub Release title\"",
            "release_asset_exists",
            "github_release_title=",
            "github_release_target=",
            "GitHub Release is missing ${label} archive",
            "crates_io_version=",
            "npm_registry_version=",
            "pypi_registry_version=",
            "npm_wrapper_version=",
            "pypi_wrapper_version=",
            "homebrew_formula_path=",
        ],
    );
    require(
        failures,
        &["scripts/release/verify-tag-verified.sh"],
        &["git fetch --quiet origin \"refs/tags/${TAG}:refs/tags/${TAG}\""],
    );
    require(
        failures,
        &["scripts/release/smoke-wrappers.sh"],
        &["reused an unversioned stale cache"],
    );
    require(
        failures,
        &["wrappers/npm/lib/installer.js"],
        &["this.role.executable"],
    );
    require(
        failures,
        &["wrappers/python/src/katana_markdown_linter/installer.py"],
        &["self.role.executable"],
    );
    require(
        failures,
        &["scripts/release/verify-task-ledger.py"],
        &[
            "Verify that the OpenSpec task ledger is release-ready.",
            "Release task ledger is not ready",
            "品質評価スコア table is missing a 合計 row",
        ],
    );
    require(
        failures,
        &[
            "scripts/release/verify-release-target.py",
            "scripts/release/published_versions.py",
        ],
        &[
            "a new minor line must start",
            "KML_RELEASE_ALLOW_VERSION_LINE_OVERRIDE",
            "api.github.com/repos",
            "prerelease",
            "draft",
        ],
    );
    require(
        failures,
        &["scripts/release/verify-npm-publish-target.js"],
        &["Unpublished on", "is already published on npm"],
    );
    require(
        failures,
        &["scripts/release/recover-accidental-release.py"],
        &[
            "KML_RELEASE_RECOVERY_CONFIRM",
            "\"dist-tag\"",
            "Yank PyPI release",
        ],
    );
}
