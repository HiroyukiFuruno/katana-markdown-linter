"""Validate the output shared by document checks and public corpus runs."""

from __future__ import annotations

import json
import pathlib
import subprocess


def file_reports(report: dict) -> dict[pathlib.Path, dict]:
    files = report["files"]
    if not isinstance(files, list):
        raise ValueError("kml files must be an array")
    reports = {}
    for item in files:
        if not isinstance(item, dict) or not isinstance(item.get("path"), str) or not item["path"]:
            raise ValueError("kml reported a file without a path")
        path = pathlib.Path(item["path"]).resolve()
        if path in reports:
            raise ValueError(f"duplicate kml report for {path}")
        if not isinstance(item.get("changed"), bool):
            raise ValueError(f"missing changed flag for {path}")
        validate_entries(item, "diagnostics", ("rule_id", "message", "severity"))
        validate_entries(item, "fix_details", ("rule_id",))
        reports[path] = item
    return reports


def validate_entries(file: dict, name: str, fields: tuple[str, ...]) -> None:
    entries = file[name]
    if not isinstance(entries, list):
        raise ValueError(f"invalid {name} for {file['path']}")
    for entry in entries:
        if not isinstance(entry, dict) or any(
            not isinstance(entry.get(field), str) or not entry[field] for field in fields
        ):
            raise ValueError(f"invalid {name} entry for {file['path']}")


def parse_report(completed: subprocess.CompletedProcess[str], paths: list[pathlib.Path]) -> dict:
    if completed.returncode not in (0, 1):
        raise RuntimeError(f"kml exited {completed.returncode}: {completed.stderr}\n{completed.stdout}")
    report = json.loads(completed.stdout)
    if not isinstance(report, dict) or report.get("errors") != []:
        raise ValueError(f"kml did not emit an error-free report: {report!r}")
    reports = file_reports(report)
    expected = {path.resolve() for path in paths}
    if not expected or expected != set(reports):
        raise ValueError(f"kml input and report paths differ: {expected ^ set(reports)}")
    summary = report["summary"]
    for field in ("total_files", "total_issues", "safe_fixable_issues"):
        if type(summary[field]) is not int or summary[field] < 0:
            raise ValueError(f"invalid kml summary.{field}")
    count = sum(len(item["diagnostics"]) for item in reports.values())
    if summary["total_files"] != len(reports) or summary["total_issues"] != count:
        raise ValueError("kml summary does not match file reports")
    if summary["safe_fixable_issues"] > count:
        raise ValueError("kml safe-fixable issue count exceeds diagnostics")
    return report


class DocumentCheck:
    def __init__(self, config: pathlib.Path, command: list[str]) -> None:
        self.config = config
        self.command = command

    def _run_kml(self, paths: list[pathlib.Path], fix: bool) -> tuple[int, dict]:
        command = [
            *self.command,
            "check",
            *(["--fix"] if fix else []),
            "--config",
            str(self.config),
            "--locale",
            "en",
            "--output",
            "json",
            *[str(path) for path in paths],
        ]
        completed = subprocess.run(command, text=True, capture_output=True, check=False)
        return completed.returncode, parse_report(completed, paths)
