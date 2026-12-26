#!/usr/bin/env python3
"""Verify that the requested release version follows the published release line."""

from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

from published_versions import StableVersion, latest_stable_version, release_line_error


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target-version", required=True, help="Release version such as v0.17.7")
    parser.add_argument("--latest-version", help="Override latest stable version for tests")
    parser.add_argument(
        "--repo",
        default="yukiyukiyukihiro/katana-markdown-linter",
        help="GitHub repository used to resolve published stable releases",
    )
    parser.add_argument(
        "--github-releases-json",
        help="Read a GitHub Releases API JSON fixture instead of calling GitHub",
    )
    return parser.parse_args()


def fail(message: str) -> int:
    print(f"Release target sanity check failed: {message}", file=sys.stderr)
    print(
        "If this is an intentional corrective release, stop and get explicit user confirmation. "
        "Then rerun with KML_RELEASE_ALLOW_VERSION_LINE_OVERRIDE=1 and document the reason.",
        file=sys.stderr,
    )
    return 1


def verify(target: StableVersion, latest: StableVersion) -> int:
    if os.environ.get("KML_RELEASE_ALLOW_VERSION_LINE_OVERRIDE") == "1":
        print("Release target sanity check override is enabled.")
        return 0
    error = release_line_error(target, latest)
    if error is not None:
        return fail(error)
    print(f"Release target sanity check passed: {latest.tag()} -> {target.tag()}.")
    return 0


def write_verification_state(version: str, blockers: list[str]) -> None:
    state_path = Path("target/release-verify-state.json")
    state_path.parent.mkdir(parents=True, exist_ok=True)

    state = {
        "version": version,
        "editor_artifacts": {
            "vscode": {"state": os.environ.get("PUBLISH_VSCODE_EXTENSION", "deferred")},
            "zed": {"state": os.environ.get("PUBLISH_ZED_EXTENSION", "deferred")},
        },
        "publish_blockers": blockers,
    }
    allowed_editor_states = {"deferred", "published"}
    editor_ok = all(
        s["state"] in allowed_editor_states
        for s in state["editor_artifacts"].values()
    )
    state["release_decision"] = "allow_release" if not blockers and editor_ok else "stop_release"
    state_path.write_text(json.dumps(state, indent=2), encoding="utf-8")
    print(f"Verification state written to {state_path}")


def main() -> int:
    args = parse_args()
    blockers = []
    try:
        target = StableVersion.parse(args.target_version)
        latest = latest_stable_version(target, args)
        result = verify(target, latest)
        if result != 0:
            blockers.append(f"Release target sanity check failed for {target.tag()}")
    except (RuntimeError, ValueError, OSError) as error:
        print(f"Release target sanity check failed: {error}", file=sys.stderr)
        blockers.append(str(error))
        result = 1

    write_verification_state(args.target_version, blockers)
    return result


if __name__ == "__main__":
    raise SystemExit(main())
