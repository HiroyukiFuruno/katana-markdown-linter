from __future__ import annotations

from typing import Any
import json
import pathlib
import shlex
import subprocess
import sys
import tempfile
import time

from bench_cases import Case
from bench_process import execute_case_once, expected_exit_codes, isolated_cwd, isolated_env, tool_version
from bench_report import case_key, failed_case, measured_case


def run_fallback_case(
    case: Case,
    runs: int,
    warmup: int,
    fix_validation: dict[str, Any] | None,
) -> dict[str, Any]:
    version = tool_version(case.tool)
    observed_exit_codes: list[int] = []
    for _ in range(warmup):
        completed = execute_case_once(case)
        if completed.returncode not in expected_exit_codes(case):
            return failed_case(case, version, completed, "warmup", fix_validation)

    samples: list[float] = []
    for _ in range(runs):
        start = time.perf_counter()
        completed = execute_case_once(case)
        elapsed_ms = (time.perf_counter() - start) * 1000.0
        observed_exit_codes.append(completed.returncode)
        if completed.returncode not in expected_exit_codes(case):
            return failed_case(case, version, completed, "measure", fix_validation)
        samples.append(elapsed_ms)

    return measured_case(
        case,
        version,
        "fallback",
        samples,
        observed_exit_codes,
        fix_validation,
    )


def run_hyperfine_case(
    case: Case,
    runs: int,
    warmup: int,
    fix_validation: dict[str, Any] | None,
) -> dict[str, Any]:
    version = tool_version(case.tool)
    assert case.tool.binary is not None
    with tempfile.TemporaryDirectory(prefix="kml-cross-tool-hyperfine-") as tmp:
        export_path = pathlib.Path(tmp) / "hyperfine.json"
        command = [
            sys.executable,
            str(pathlib.Path(__file__).with_name("cross-tool-cli-benchmark.py").resolve()),
            "run-case",
            "--tool",
            case.tool.name,
            "--binary",
            str(case.tool.binary),
            "--mode",
            case.mode,
            "--workflow",
            case.workflow,
            "--corpus-kind",
            case.corpus_kind,
            "--corpus",
            str(case.corpus),
        ]
        if case.config:
            command.extend(["--config", str(case.config)])
        hyperfine_command = [
            "hyperfine",
            "--warmup",
            str(warmup),
            "--runs",
            str(runs),
            "--export-json",
            str(export_path),
            "--command-name",
            case_key(case),
            shlex.join(command),
        ]
        completed = subprocess.run(
            hyperfine_command,
            text=True,
            capture_output=True,
            check=False,
            env=isolated_env(),
            cwd=isolated_cwd(),
        )
        if completed.returncode != 0:
            return failed_case(case, version, completed, "hyperfine", fix_validation)
        payload = json.loads(export_path.read_text(encoding="utf-8"))
        times = [float(value) * 1000.0 for value in payload["results"][0]["times"]]
        return measured_case(case, version, "hyperfine", times, [], fix_validation)
