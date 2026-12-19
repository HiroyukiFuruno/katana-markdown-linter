## Why

Keeping reports in the build directory makes a diagnostic record depend on retaining large intermediate files. Issue #156 requires independent lifetimes for reports and the executables that produce them.

## What Changes

- Verify two runs and save their diagnostics outside Cargo output.
- Migrate the development linter, MCP runtime, editor client and CI tools.

## Capabilities

### Modified Capabilities

- `performance-benchmarking` changes the default report location and verifies retained output across runs.

## Impact

The CLI and rules are unchanged. The VS Code extension requires version 1.91 or later.
