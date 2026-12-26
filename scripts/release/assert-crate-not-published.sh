#!/usr/bin/env bash
set -euo pipefail

VERSION_BARE="${1:?version is required}"
PACKAGE="${2:-katana-markdown-linter}"

python3 - "$PACKAGE" "$VERSION_BARE" <<'PYINDEX'
import sys

from scripts.release.registry_check import crate_versions

package, version = sys.argv[1:]
if version in crate_versions(package):
    raise SystemExit(
        f"{package} {version} is already published on crates.io.\n"
        "Bump Cargo.toml before dispatching a crates.io publish release."
    )
print(f"{package} {version} is not published on crates.io.")
PYINDEX
