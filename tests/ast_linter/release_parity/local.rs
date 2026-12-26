use super::require;

pub(super) fn verify(failures: &mut Vec<String>) {
    require(failures,&["just/release.just"],&[
        "release-target-check:",
        "scripts/release/verify-release-target.py",
        "release-recovery-plan:",
        "release-recover:",
        "scripts/release/recover-accidental-release.py",
        "release-check: release-target-check fmt-check lint ast-lint schema-check release-test dogfood coverage-blocking examples mcp-build mcp-stdio-smoke mcp-remote-build mcp-remote-smoke mcpb-smoke server-json-validate action-smoke binary-smoke mcp-binary-smoke homebrew-formula-check wrapper-smoke npm-package-check npm-publish-target-check pypi-package-check wrapper-publish-gate homebrew-publish-gate editor-publish-gate document-answer-fix public-confidence editor-extension-check",
        "binary-smoke: binary-package",
        "homebrew-formula-check: homebrew-formula",
        "wrapper-smoke: binary-package mcp-binary-package",
        "npm-package-check:",
        "scripts/release/verify-npm-package.js",
        "npm-publish-target-check:",
        "scripts/release/verify-npm-publish-target.js",
        "pypi-package-check:",
        "scripts/release/verify-pypi-package.py",
        "release-task-ledger-check:",
        "release-test:",
        "cargo test --all-features --locked",
        "scripts/release/assert-crate-not-published.sh",
        "scripts/release/verify-task-ledger.py",
        "release-verify:",
        "scripts/release/verify-release-published.sh",
        "publish_npm_wrapper=true",
        "publish_pypi_wrapper=true",
    ]);
    require(failures, &["just/dogfood.just"], &["document-answer-fix:"]);
    require(
        failures,
        &["just/mcp.just"],
        &[
            "mcp-release-build:",
            "mcp-remote-build:",
            "mcp-remote-smoke:",
            "mcpb-package: mcp-release-build",
            "mcpb-smoke: mcpb-package",
            "server-json-validate: mcp-server-json",
        ],
    );
    require(
        failures,
        &["scripts/ci/document_answer_fix_runner.py"],
        &["AnswerValidationRunner"],
    );
    require(
        failures,
        &["scripts/ci/document_answer_validator.py"],
        &[
            "answer_diagnostics",
            "answer fixture changes when fixed again",
        ],
    );
}
