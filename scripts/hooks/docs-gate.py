#!/usr/bin/env python3
"""Conservative, fail-closed README scope and validation for CI and hooks."""

import os
import posixpath
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit


README = b"README.md"
ZERO = re.compile(r"^0+$")
OID = re.compile(r"^[0-9a-f]{40,64}$")


def git(*args):
    return subprocess.check_output(["git", *args], stderr=subprocess.DEVNULL)


def changed(diff_args):
    raw = git("diff", "--raw", "-z", "--no-renames", "--no-abbrev", *diff_args)
    fields = raw.split(b"\0")
    if not raw or fields.pop() != b"" or len(fields) % 2:
        return False
    for meta, path in zip(fields[::2], fields[1::2]):
        match = re.fullmatch(rb":100644 100644 [0-9a-f]+ [0-9a-f]+ M", meta)
        if not match or path != README:
            return False
    # The existing AST gate binds this generated table to the public rule
    # catalog. A README fast path cannot change or remove that contract.
    if diff_args == ["--cached", "HEAD"]:
        return rule_map_unchanged("HEAD", "")
    if len(diff_args) == 2:
        return rule_map_unchanged(*diff_args)
    return False


def rule_map_unchanged(base, head):
    def section(rev):
        text = readme(rev)
        matches = list(re.finditer(r"^## Rule Map[ \t]*\n.*?(?=^## |\Z)", text, re.M | re.S))
        if len(matches) != 1:
            return None
        return matches[0].group(0)

    old, new = section(base), section(head)
    return old is not None and old == new


def range_docs(base, head):
    # Every newly introduced commit must itself modify README only.  Net
    # diff alone could hide a code change followed by a revert.
    ancestry = subprocess.run(["git", "merge-base", "--is-ancestor", base, head])
    if ancestry.returncode == 1:
        return False
    ancestry.check_returncode()
    commits = git("rev-list", "--reverse", f"{base}..{head}").decode().splitlines()
    if not commits or not changed([base, head]):
        return False
    for commit in commits:
        parents = git("rev-list", "--parents", "-n", "1", commit).decode().split()
        if len(parents) < 2 or not changed([parents[1], commit]):
            return False
    return True


def release_ref(ref):
    return ref.startswith(("refs/heads/release/", "release/", "refs/tags/"))


def readme(rev):
    return git("show", f"{rev}:README.md").decode("utf-8", errors="strict")


def validate(diff_args, rev):
    subprocess.run(["git", "diff", "--check", *diff_args], check=True)
    text = readme(rev)
    # Match the public documentation AST guard's Unicode ranges.
    if re.search(r"[\u3040-\u30ff\u3400-\u9fff\uf900-\ufaff]", text):
        raise ValueError("Public README must be written in English")
    if "\x00" in text or not text.strip() or re.search(r"^(<<<<<<<|=======\s*$|>>>>>>>)", text, re.M):
        raise ValueError("README contains conflict markers, NUL or empty content")
    fence = None
    visible = []
    for line in text.splitlines():
        marker = re.match(r"^\s{0,3}(`{3,}|~{3,})(.*)$", line)
        if marker:
            token, info = marker.groups()
            if fence is None:
                fence = token
                continue
            if token[0] == fence[0] and len(token) >= len(fence) and not info.strip():
                fence = None
                continue
        if fence is None:
            visible.append(line)
    if fence:
        raise ValueError("README contains an unclosed Markdown fence")
    body = "\n".join(visible)
    links = re.findall(r"\]\(([^)\s]+)(?:\s+[^)]*)?\)", body)
    links += re.findall(r'\b(?:href|src)\s*=\s*["\']([^"\']+)["\']', body)
    links += re.findall(r"^\s{0,3}\[[^\]]+\]:\s*<?([^>\s]+)", body, re.M)
    for target in links:
        target = target.strip("<>")
        parsed = urlsplit(target)
        if parsed.scheme:
            if parsed.scheme in {"http", "https"} and (not parsed.hostname or any(c.isspace() for c in target)):
                raise ValueError(f"Invalid HTTP(S) link: {target}")
            continue
        if not parsed.path or target.startswith("//"):
            continue
        path = posixpath.normpath(unquote(parsed.path))
        if path.startswith(("/", "../")) or path == "..":
            raise ValueError(f"README link escapes repository: {target}")
        if rev:
            git("cat-file", "-e", f"{rev}:{path}")
        else:
            # A staged link must resolve in the index, not untracked working files.
            if not git("ls-files", "-z", "--", path, path + "/"):
                raise ValueError(f"README local target not tracked: {target}")


def scope(mode, args):
    if mode == "staged":
        if release_ref(os.getenv("GIT_BRANCH", "")) or release_ref(git("symbolic-ref", "-q", "HEAD").decode().strip()):
            return None
        if changed(["--cached", "HEAD"]):
            return [(["--cached", "HEAD"], "")]
    elif mode == "ci":
        base, head, ref = args
        if release_ref(ref) or not all(OID.fullmatch(x) and not ZERO.fullmatch(x) for x in (base, head)):
            return None
        if range_docs(base, head):
            return [([base, head], head)]
    elif mode == "pushed":
        return pushed_scope()


def pushed_scope():
    head = git("rev-parse", "HEAD").decode().strip()
    changes = []
    deleted = False
    for row in sys.stdin:
        local, oid, remote, base = row.split()
        if not OID.fullmatch(oid) or not OID.fullmatch(base):
            raise ValueError("Invalid pre-push object ID")
        if local == "(delete)" and ZERO.fullmatch(oid):
            if not remote.startswith(("refs/heads/", "refs/tags/")) or ZERO.fullmatch(base):
                raise ValueError("Invalid remote ref deletion")
            deleted = True
            continue
        tag = local.startswith("refs/tags/") and remote.startswith("refs/tags/")
        target = git("rev-parse", f"{oid}^{{commit}}").decode().strip() if tag else oid
        if target != head:
            raise ValueError("Push one checked-out commit at a time")
        changes.append((local, remote, base, oid))
    if deleted and not changes:
        return "noop"
    if git("status", "--porcelain", "--untracked-files=no").strip():
        raise ValueError("Commit tracked working-tree changes before pushing")
    if deleted or not changes:
        return None
    checks = []
    for local, remote, base, oid in changes:
        if any(release_ref(ref) or not ref.startswith("refs/heads/") for ref in (local, remote)):
            return None
        if ZERO.fullmatch(base) or not range_docs(base, oid):
            return None
        checks.append(([base, oid], oid))
    return checks


def main():
    mode, *args = sys.argv[1:]
    try:
        checks = scope(mode, args)
        if checks == "noop":
            print("noop")
        elif not checks:
            print("full")
        else:
            for diff_args, rev in checks:
                validate(diff_args, rev)
            print("docs")
    except (ValueError, OSError, subprocess.CalledProcessError) as exc:
        print(f"README validation failed: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
