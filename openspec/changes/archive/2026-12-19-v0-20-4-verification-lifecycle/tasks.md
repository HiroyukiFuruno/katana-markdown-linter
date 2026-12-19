## 1. Implementation

- [x] 1.1 Update dependencies and verify the editor connection.
- [x] 1.2 Isolate Cargo output and preserve reports and exit status.

## 2. Verification and delivery

- [x] 2.1 Verify both report rounds, the release gate and wrapper cleanup.
- [x] 2.2 Confirm signatures, Draft review and CI before merging.
- [x] 2.3 Verify published packages, tag, checksums and distribution channels.

## 品質評価スコア

| 項目 | 最大 | 現在 |
| --- | --- | --- |
| 実装と回帰 | 40 | 40 |
| リリース前検証 | 30 | 30 |
| レビュー、CI と公開 | 30 | 30 |
| 合計 | 100 | 100 |

## Evidence

- [PR #166](https://github.com/HiroyukiFuruno/katana-markdown-linter/pull/166) passed preflight and all three OS checks. The staged-file regression is covered and the review thread is resolved.
- The [release workflow](https://github.com/HiroyukiFuruno/katana-markdown-linter/actions/runs/50472494851) passed all eight jobs. The signed tag targets the merge commit.
- The [published release](https://github.com/HiroyukiFuruno/katana-markdown-linter/releases/tag/v0.20.4) contains 30 assets. All 14 checksums match their asset digests.
- The npm version became visible after the first registry lookup. The complete release verification then passed for crates.io, npm, PyPI and both Homebrew formulae. The MCP Registry bundle hash also matches. See `issues/156/release-delivery.json`.
