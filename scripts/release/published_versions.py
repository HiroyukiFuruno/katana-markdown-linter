"""Read only published stable releases for release-line checks."""

from __future__ import annotations

import argparse
import json
import os
import re
import time
from dataclasses import dataclass
from pathlib import Path
from urllib import request


@dataclass(frozen=True, order=True)
class StableVersion:
    major: int
    minor: int
    patch: int

    @classmethod
    def parse(cls, value: str) -> "StableVersion":
        match = re.fullmatch(r"v?(\d+)\.(\d+)\.(\d+)", value.strip())
        if match is None:
            raise ValueError(f"expected a stable version like v1.2.3, got {value!r}")
        return cls(*(int(group) for group in match.groups()))

    def bare(self) -> str:
        return f"{self.major}.{self.minor}.{self.patch}"

    def tag(self) -> str:
        return f"v{self.bare()}"


def release_line_error(target: StableVersion, latest: StableVersion) -> str | None:
    if target <= latest:
        return f"{target.tag()} is not newer than latest stable release {latest.tag()}."
    if target.major == latest.major and target.minor == latest.minor:
        expected = StableVersion(latest.major, latest.minor, latest.patch + 1)
        reason = f"patch releases must be consecutive: expected {expected.tag()}"
    elif target.major == latest.major and target.minor == latest.minor + 1:
        expected = StableVersion(latest.major, latest.minor + 1, 0)
        reason = f"a new minor line must start at {expected.tag()}"
    elif target.major == latest.major + 1:
        expected = StableVersion(latest.major + 1, 0, 0)
        reason = f"a new major line must start at {expected.tag()}"
    else:
        return f"{target.tag()} skips over latest stable release {latest.tag()}."
    if target == expected:
        return None
    return f"{reason} after {latest.tag()}, got {target.tag()}."


def github_request_headers() -> dict[str, str]:
    headers = {
        "Accept": "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28",
        "User-Agent": "katana-markdown-linter-release-target-check",
    }
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    if token:
        headers["Authorization"] = f"Bearer {token}"
    return headers


def github_api_request_json(url: str) -> object:
    api_request = request.Request(url, headers=github_request_headers())
    for delay in (1, 2, None):
        try:
            with request.urlopen(api_request, timeout=20) as response:
                return json.load(response)
        except OSError as exc:
            if delay is None:
                raise RuntimeError(f"could not read GitHub releases: {exc}") from exc
            time.sleep(delay)


def published_versions(payload: object) -> list[StableVersion]:
    if isinstance(payload, dict):
        payload = [payload]
    if not isinstance(payload, list):
        raise ValueError("GitHub Releases payload must be an object or array")
    versions = []
    for release in payload:
        if not isinstance(release, dict) or not isinstance(release.get("tag_name"), str):
            raise ValueError("GitHub Release is missing a tag")
        if not all(type(release.get(key)) is bool for key in ("draft", "prerelease")):
            raise ValueError("GitHub Release is missing publication flags")
        if release["draft"] or release["prerelease"]:
            continue
        name = release["tag_name"]
        if re.fullmatch(r"v?\d+\.\d+\.\d+", name):
            versions.append(StableVersion.parse(name))
    return versions


def latest_stable_version(target: StableVersion, args: argparse.Namespace) -> StableVersion:
    if args.latest_version:
        return StableVersion.parse(args.latest_version)
    if args.github_releases_json:
        payload = json.loads(Path(args.github_releases_json).read_text(encoding="utf-8"))
    else:
        url = f"https://api.github.com/repos/{args.repo}/releases"
        payload = github_api_request_json(f"{url}/latest")
        if not isinstance(payload, dict) or not published_versions(payload):
            raise ValueError("GitHub releases/latest did not return a stable release")
        if payload["tag_name"] in (target.tag(), target.tag()[1:]):
            payload = github_api_request_json(f"{url}?per_page=100")
    versions = [version for version in published_versions(payload) if version != target]
    if not versions:
        raise ValueError("no previous stable GitHub release could be verified")
    return max(versions)
