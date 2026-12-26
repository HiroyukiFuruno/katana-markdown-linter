from __future__ import annotations

from typing import Any
import pathlib
import shlex
import statistics
import subprocess

from bench_cases import COMMON_SUBSET_RULES, Case
from bench_process import command_for_case, expected_exit_codes


def measured_case(
    case: Case,
    version: str | None,
    timing_method: str,
    samples: list[float],
    observed_exit_codes: list[int],
    fix_validation: dict[str, Any] | None,
) -> dict[str, Any]:
    return {
        **base_case(case, version),
        "status": "measured",
        "skip_reason": None,
        "failure_reason": None,
        "timing_method": timing_method,
        "runs": len(samples),
        "sample_ms": samples,
        "mean_ms": statistics.fmean(samples),
        "median_ms": statistics.median(samples),
        "min_ms": min(samples),
        "max_ms": max(samples),
        "stddev_ms": statistics.pstdev(samples) if len(samples) > 1 else 0.0,
        "observed_exit_codes": observed_exit_codes,
        "fix_validation": fix_validation,
    }


def skipped_case(case: Case, reason: str) -> dict[str, Any]:
    return {
        **base_case(case, None),
        "status": "skipped",
        "skip_reason": reason,
        "failure_reason": None,
        "timing_method": None,
        "runs": 0,
        "sample_ms": [],
        "mean_ms": None,
        "median_ms": None,
        "min_ms": None,
        "max_ms": None,
        "stddev_ms": None,
        "observed_exit_codes": [],
        "fix_validation": None,
    }


def failed_case(
    case: Case,
    version: str | None,
    completed: subprocess.CompletedProcess[str],
    phase: str,
    fix_validation: dict[str, Any] | None,
) -> dict[str, Any]:
    reason = (
        f"{phase} command exited {completed.returncode}; "
        f"expected {sorted(expected_exit_codes(case))}"
    )
    payload = base_case(case, version)
    payload["detected_limitations"] = [
        *payload["detected_limitations"],
        *output_detected_limitations(completed),
    ]
    return {
        **payload,
        "status": "failed",
        "skip_reason": None,
        "failure_reason": reason,
        "timing_method": None,
        "runs": 0,
        "sample_ms": [],
        "mean_ms": None,
        "median_ms": None,
        "min_ms": None,
        "max_ms": None,
        "stddev_ms": None,
        "observed_exit_codes": [completed.returncode],
        "fix_validation": fix_validation,
    }


def output_detected_limitations(completed: subprocess.CompletedProcess[str]) -> list[str]:
    output = f"{completed.stdout}\n{completed.stderr}".lower()
    config_terms = ("config", "option", "rule", "unknown", "unsupported", "invalid")
    if any(term in output for term in config_terms):
        return ["command output indicates a tool-specific config or rule limitation"]
    return []


def base_case(case: Case, version: str | None) -> dict[str, Any]:
    command = command_display_for_case(case)
    return {
        "tool": case.tool.name,
        "tool_version": version,
        "name": case.name,
        "mode": case.mode,
        "workflow": case.workflow,
        "corpus_kind": case.corpus_kind,
        "corpus": str(case.source_corpus or case.corpus),
        "command": command,
        "expected_exit_codes": sorted(expected_exit_codes(case)),
        "enabled_rules": COMMON_SUBSET_RULES if case.mode == "common" else None,
        "detected_limitations": detected_limitations(case),
    }


def command_display_for_case(case: Case) -> str:
    if case.tool.binary is None:
        return ""
    if case.workflow == "fix" and case.tool.name == "mado":
        return ""
    return shlex.join(command_for_case(case, pathlib.Path("$CORPUS")))


def detected_limitations(case: Case) -> list[str]:
    limitations = []
    if case.mode == "default":
        limitations.append("default mode uses each tool's own enabled rule set")
    if case.mode == "common" and case.tool.name == "rumdl":
        limitations.append("rumdl common mode uses global enable list")
    if case.workflow == "fix" and case.tool.name == "mado":
        limitations.append("mado fix workflow is not configured")
    return limitations


def case_key(case: Case) -> str:
    return f"{case.tool.name}:{case.mode}:{case.name}"
