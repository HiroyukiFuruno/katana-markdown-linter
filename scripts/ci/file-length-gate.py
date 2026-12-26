#!/usr/bin/env python3
"""Reject implementation files longer than 200 physical lines."""

from __future__ import annotations

import argparse
import os
import subprocess
from pathlib import Path


LIMIT = 200
IMPLEMENTATION_SUFFIXES = {
    ".c", ".cc", ".cpp", ".cs", ".go", ".h", ".java", ".js", ".jsx",
    ".kt", ".just", ".ps1", ".mjs", ".cjs", ".bash", ".zsh", ".py", ".rb", ".rs", ".sh", ".swift", ".ts", ".tsx", ".mts", ".cts", ".ksh", ".fish", ".psm1", ".bashrc", ".lua",
}


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    scope = parser.add_mutually_exclusive_group()
    scope.add_argument("--all", action="store_true", help="Inspect all tracked and new implementation files")
    scope.add_argument("--staged", action="store_true", help="Inspect changes in the Git index")
    scope.add_argument("--paths", nargs="*", help="Explicit files to inspect")
    scope.add_argument("--base-ref", help="Git ref used to find changed files")
    return parser.parse_args()


def git_paths(base_ref: str | None) -> list[Path]:
    def paths_for(*args: str) -> set[Path]:
        data = subprocess.check_output(["git", *args])
        return {Path(os.fsdecode(name)) for name in data.split(b"\0") if name}

    if base_ref and not base_ref.strip("0"):
        return sorted(paths_for("ls-files", "-z"))
    revision = f"{base_ref}...HEAD" if base_ref else "HEAD"
    paths = paths_for("diff", "-z", "--name-only", "--no-renames", "--diff-filter=AMT", revision, "--")
    paths.update(paths_for("ls-files", "-z", "--others", "--exclude-standard"))
    return sorted(paths)


def implementation_paths(args: argparse.Namespace) -> list[Path]:
    base_ref = args.base_ref or os.environ.get("BASE_SHA") or os.environ.get("GITHUB_BASE_REF")
    if args.staged:
        data = subprocess.check_output([
            "git", "diff", "--cached", "--raw", "-z", "--no-renames", "--diff-filter=AMT", "--",
        ])
        fields = data.split(b"\0")[:-1]
        paths = [Path(os.fsdecode(name)) for metadata, name in zip(fields[::2], fields[1::2])
                 if metadata.split()[1].startswith(b"100")]
        return [path for path in paths if implementation(path)]
    if args.all:
        files = subprocess.check_output(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"])
        paths = [Path(os.fsdecode(name)) for name in files.split(b"\0") if name]
    else:
        paths = [Path(path) for path in args.paths] if args.paths is not None else git_paths(base_ref)
    return [path for path in paths if path.is_file() and not path.is_symlink()
            and implementation(path)]


def implementation(path: Path) -> bool:
    return (path.suffix in IMPLEMENTATION_SUFFIXES or path.name in {"Justfile", "Makefile"}
            or ".githooks" in path.parts or (not path.suffix and "scripts" in path.parts))


def violations(paths: list[Path], staged: bool = False) -> list[tuple[Path, int]]:
    result = []
    for path in paths:
        content = (subprocess.check_output(["git", "cat-file", "blob", ":" + path.as_posix()])
                   if staged else path.read_bytes())
        line_count = len(content.decode("utf-8").splitlines())
        if line_count > LIMIT:
            result.append((path, line_count))
    return result


def main() -> int:
    args = parse_args()
    paths = implementation_paths(args)
    failures = violations(paths, args.staged)
    if failures:
        for path, count in failures:
            print(f"{path}: File exceeds {LIMIT}-line limit (current: {count})")
        return 1
    print(f"Implementation file length gate passed: {len(paths)} file(s), limit={LIMIT}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
