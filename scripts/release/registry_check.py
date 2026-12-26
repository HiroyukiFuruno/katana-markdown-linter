"""Check availability against the published history of an existing Rust crate."""

import json
import re
from urllib.request import Request, urlopen


def parse_versions(package: str, rows) -> set[str]:
    versions = set()
    for row in rows:
        entry = json.loads(row)
        if not isinstance(entry, dict) or entry.get("name") != package:
            raise ValueError(f"unexpected crate metadata for {package}")
        version = entry.get("vers")
        if not isinstance(version, str) or not version or version in versions:
            raise ValueError(f"invalid version entry for {package}")
        versions.add(version)
    if not versions:
        raise ValueError(f"empty crates.io index for {package}")
    return versions


def crate_versions(package: str) -> set[str]:
    if not re.fullmatch(r"[a-z0-9_-]{4,}", package):
        raise ValueError("expected a lowercase package name of at least four characters")
    path = f"{package[:2]}/{package[2:4]}/{package}"
    request = Request(f"https://index.crates.io/{path}", headers={"User-Agent": f"{package}-release"})
    with urlopen(request, timeout=30) as response:
        if response.status != 200:
            raise ValueError(f"incomplete index for {package}: HTTP {response.status}")
        return parse_versions(package, response)
