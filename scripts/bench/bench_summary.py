from __future__ import annotations

from typing import Any
import pathlib


def markdown_summary(report: dict[str, Any]) -> str:
    lines = [
        "# Cross-Tool CLI Benchmark",
        "",
        f"- Schema version: {report['schema_version']}",
        f"- Timing method: {report['timing_method']}",
        f"- Runs: {report['runs']}",
        f"- Warmup: {report['warmup']}",
        "",
        "| Tool | Mode | Case | Status | Median ms | Version | Note |",
        "| --- | --- | --- | --- | ---: | --- | --- |",
    ]
    for case in report["cases"]:
        median = case["median_ms"]
        median_text = f"{median:.3f}" if isinstance(median, (int, float)) else ""
        note = case["skip_reason"] or case["failure_reason"] or ""
        if not note and case.get("fix_validation"):
            note = fix_validation_note(case["fix_validation"])
        lines.append(
            "| {tool} | {mode} | {case} | {status} | {median} | {version} | {note} |".format(
                tool=case["tool"],
                mode=case["mode"],
                case=case["name"],
                status=case["status"],
                median=median_text,
                version=case["tool_version"] or "",
                note=note.replace("|", "/"),
            )
        )
    return "\n".join(lines)


def fix_validation_note(validation: dict[str, Any]) -> str:
    before = validation.get("before_issues")
    after = validation.get("after_issues")
    status = validation["status"]
    if isinstance(before, int) and isinstance(after, int):
        return f"fix validation: {status} ({before}->{after})"
    return f"fix validation: {status}"


def print_summary(
    report: dict[str, Any],
    output_path: pathlib.Path,
    summary_path: pathlib.Path,
) -> None:
    print("Cross-tool benchmark summary:")
    for case in report["cases"]:
        if case["status"] == "measured":
            print(
                "- {tool} {mode} {case}: median={median:.3f}ms".format(
                    tool=case["tool"],
                    mode=case["mode"],
                    case=case["name"],
                    median=case["median_ms"],
                )
            )
        elif case["status"] == "skipped":
            print(
                "- {tool} {mode} {case}: skipped ({reason})".format(
                    tool=case["tool"],
                    mode=case["mode"],
                    case=case["name"],
                    reason=case["skip_reason"],
                )
            )
        else:
            print(
                "- {tool} {mode} {case}: failed ({reason})".format(
                    tool=case["tool"],
                    mode=case["mode"],
                    case=case["name"],
                    reason=case["failure_reason"],
                )
            )
    print(f"JSON report: {output_path}")
    print(f"Markdown summary: {summary_path}")
