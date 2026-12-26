# KML v0.20.5 dependency evidence

upstream release: [katana-ast-lint 0.7.0](https://github.com/yukiyukiyukihiro/katana-ast-lint/releases/tag/v0.7.0)
was published before this update. The lockfile uses crates.io and its checksum
matches the release archive (`acc6f255c2b05f43d1c425f515e026dc11486b2713f56bb8c17b7eaf634395ba`).

api migration note: The standard AST gate now enforces 200 physical lines
for tests and production code and rejects discarded errors and excess nesting.
Configured rules share a typed settings reader. Invalid values are reported
before unsafe fixes write files. The CLI, editor and MCP interfaces retain
their existing protocols.

The root crate uses rmcp 3.17.0 and resolves Tokio 1.55.0. Axum 0.8.9 requires
exactly matchit 0.8.4. Both root and Zed lockfile checks reported zero updates.
The VS Code extension uses TypeScript 7.1.2 to compile. The ESLint parser uses
TypeScript 6.0.3 to meet the typescript-eslint 8.77.0 peer constraint
(`>=4.8.4 <6.1.0`). CI sets up Node.js 26 and Python 3.15. The Python package
uses setuptools 84.2.1 or newer. All 35 external action references across
nine actions match release commits, including taiki-e/install-action v2.91.9.

verification evidence: The default-branch markdownlint drift check passed.
The npm publication check distinguished the requested missing version from
network failures. The crates.io check rejected a connection failure and the
published 0.20.4, then accepted 0.20.5. The partial publication checks
verified each rejection reason. The local release checks include CLI and
MCP startup, wrapper launches, Homebrew formula checks, package creation
and a crates.io dry run.
