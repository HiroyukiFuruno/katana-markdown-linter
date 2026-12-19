# Dependency and verification changes for v0.20.4

upstream release: [katana-ast-lint 0.6.0](https://github.com/HiroyukiFuruno/katana-ast-lint/releases/tag/v0.6.0)
was downloaded from crates.io before updating the manifest and lockfile.

api migration note: The AST tests use the shared runner without exchanging syn
types. The VS Code client now requires VS Code 1.91 or later and a log output
channel. The extension compiles with TypeScript 7.1.2. ESLint uses TypeScript
6.0.3 because typescript-eslint 8.76.0 declares a peer range below 6.1.
The Zed lockfile and the pinned CI actions were refreshed.

verification evidence: The 27 AST tests, dogfood with zero diagnostics, and
release checks passed on macOS. Coverage measured 847 uncovered lines against
the limit of 881. The extension compiled and passed lint and package checks.
The local extension recipe skips interactive UI tests. Wrapper smoke checks
exercised the npm and Python commands, including remote MCP server shutdown.

Both report rounds completed all four steps, with six readable JSON reports
and no remaining private target. The report-only runs included individual
ratios above 1.40 during concurrent builds. The separate `just perf-check-strict`
run passed all 20 cases at the existing 1.40 limit.
