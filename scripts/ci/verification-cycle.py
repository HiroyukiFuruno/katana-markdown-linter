#!/usr/bin/env python3
"""Run two report-first verification rounds with one disposable kml binary."""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
from pathlib import Path
import shlex
import shutil
import signal
import subprocess
import sys


ACTIVE: subprocess.Popen[str] | None = None
INTERRUPTED: int | None = None


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-dir", type=Path)
    parser.add_argument("--rounds", type=int, default=2)
    parser.add_argument("--iterations", type=int, default=20)
    parser.add_argument("--samples", type=int, default=5)
    parser.add_argument("--warmup", type=int, default=1)
    parser.add_argument("--cross-runs", type=int, default=5)
    parser.add_argument("--cross-warmup", type=int, default=1)
    return parser.parse_args()


def forward(signum: int, _frame: object) -> None:
    global INTERRUPTED
    INTERRUPTED = signum
    if ACTIVE is not None and ACTIVE.poll() is None:
        try:
            if os.name == "posix":
                os.killpg(ACTIVE.pid, signum)
            else:
                ACTIVE.terminate()
        except ProcessLookupError:
            pass


def status_code(returncode: int) -> int:
    if INTERRUPTED is not None:
        return 128 + INTERRUPTED
    return 128 + -returncode if returncode < 0 else returncode


def run_step(name: str, command: list[str], run_dir: Path) -> int:
    global ACTIVE
    log_path = run_dir / f"{name}.log"
    try:
        if INTERRUPTED is not None:
            log_path.write_text("Interrupted before launch", encoding="utf-8")
            return 128 + INTERRUPTED
        ACTIVE = subprocess.Popen(
            command,
            cwd=Path(__file__).parents[2],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            start_new_session=os.name == "posix",
        )
        output, _ = ACTIVE.communicate()
        code = status_code(ACTIVE.returncode)
    except OSError as error:
        output, code = f"{error}\n", 127
    finally:
        ACTIVE = None
    log_path.write_text(output, encoding="utf-8")
    print(f"{name}: exit={code}; log={log_path}")
    return code


def safe_remove(path: Path) -> tuple[bool, str]:
    if not path.exists():
        return True, "already absent"
    lsof = shutil.which("lsof")
    if lsof is None:
        return False, "lsof is unavailable; retained disposable output"
    check = subprocess.run([lsof, "-t", "+D", str(path)], capture_output=True, text=True)
    if check.returncode != 1 or check.stdout or check.stderr:
        return False, "disposable output is busy or could not be verified"
    try:
        shutil.rmtree(path)
    except OSError as error:
        return False, f"disposable output was not removed: {error}"
    return True, "removed after final use"


def verify_reports(reports: Path) -> None:
    for name in ("dogfood.json", "perf.json", "cross-tool.json"):
        value = json.loads((reports / name).read_text(encoding="utf-8"))
        if not isinstance(value, dict) or not value:
            raise ValueError(f"invalid report: {name}")
    if not (reports / "cross-tool.md").read_text(encoding="utf-8").strip():
        raise ValueError("empty comparison summary")


def write_summary(run_dir: Path, records: list[dict[str, object]], cleanup: dict[str, object]) -> None:
    manifest = {"schema_version": 1, "rounds": records, "cleanup": cleanup}
    (run_dir / "verification.json").write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    lines = ["# Verification cycle", "", "| Round | Step | Exit | Log |", "| --- | --- | ---: | --- |"]
    for record in records:
        for step in record["steps"]:  # type: ignore[index]
            lines.append(f"| {record['round']} | {step['name']} | {step['exit_code']} | `{step['log']}` |")
    lines += ["", f"Cleanup: {cleanup['status']} ({cleanup['detail']})", ""]
    (run_dir / "verification.md").write_text("\n".join(lines), encoding="utf-8")


def main() -> int:
    args = parse_args()
    if args.rounds != 2:
        raise SystemExit("--rounds must be exactly 2 for the Issue #156 contract")
    root = Path(__file__).parents[2]
    run_dir = args.run_dir or root / "tmp" / "verification" / (
        "run-" + dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    )
    run_dir = run_dir.resolve()
    run_dir.mkdir(parents=True, exist_ok=False)
    build_dir = run_dir / "cargo-target"
    os.environ["CARGO_BUILD_BUILD_DIR"] = str(build_dir)
    os.environ["CARGO_TARGET_DIR"] = str(build_dir)
    binary = build_dir / "release" / ("kml.exe" if os.name == "nt" else "kml")
    records: list[dict[str, object]] = []
    cleanup = {"status": "not-run", "detail": "verification did not finish"}
    signals = [signal.SIGINT, signal.SIGTERM]
    if hasattr(signal, "SIGHUP"):
        signals.append(signal.SIGHUP)
    handlers = {number: signal.signal(number, forward) for number in signals}
    try:
        build_code = run_step(
            "build",
            ["cargo", "build", "--release", "--bin", "kml", "--locked", "--target-dir", str(build_dir)],
            run_dir,
        )
        if build_code:
            records.append({"round": 0, "steps": [{"name": "build", "exit_code": build_code, "log": "build.log"}]})
            return build_code
        for number in range(1, args.rounds + 1):
            round_dir = run_dir / f"round-{number}"
            round_dir.mkdir()
            reports = round_dir / "reports"
            reports.mkdir()
            steps: list[dict[str, object]] = []
            dogfood = [sys.executable, str(root / "scripts/ci/dogfood-baseline.py"), "--baseline",
                       str(root / "tests/fixtures/dogfood-baseline.json"), "--report", str(reports / "dogfood.json"), "--",
                       str(binary), "check", "README.md", "docs", "openspec", "--config", ".markdownlint-dogfood.json",
                       "--locale", "en", "--force-exclude", "--exclude", "openspec/changes/archive/**", "--exclude", "target/**", "--output", "json"]
            perf = ["cargo", "run", "--release", "--example", "perf_benchmark", "--locked", "--target-dir", str(build_dir), "--",
                    "--output", str(reports / "perf.json"), "--iterations", str(args.iterations), "--samples", str(args.samples), "--warmup", str(args.warmup)]
            compare = [sys.executable, str(root / "scripts/ci/perf-check.py"), "--baseline",
                       str(root / "tests/fixtures/perf-baseline.json"), "--report", str(reports / "perf.json")]
            cross = [sys.executable, str(root / "scripts/bench/cross-tool-cli-benchmark.py"),
                     *shlex.split(os.environ.get("CROSS_TOOL_ARGS", "")), "--kml", str(binary),
                     "--output", str(reports / "cross-tool.json"), "--summary", str(reports / "cross-tool.md"),
                     "--runs", str(args.cross_runs), "--warmup", str(args.cross_warmup)]
            for name, command in (("dogfood", dogfood), ("performance", perf), ("performance-check", compare), ("cross-tool", cross)):
                code = run_step(name, command, round_dir)
                steps.append({"name": name, "exit_code": code, "log": f"round-{number}/{name}.log"})
                if code:
                    records.append({"round": number, "steps": steps})
                    return code
            records.append({"round": number, "steps": steps})
            try:
                verify_reports(reports)
            except (OSError, ValueError) as error:
                cleanup = {"status": "not-run", "detail": str(error)}
                print(error, file=sys.stderr)
                return 1
        write_summary(run_dir, records, cleanup)
        removed, detail = safe_remove(build_dir)
        cleanup = {"status": "passed" if removed else "failed", "detail": detail}
        if INTERRUPTED is not None:
            return 128 + INTERRUPTED
        return 0 if removed else 1
    finally:
        write_summary(run_dir, records, cleanup)
        for number, handler in handlers.items():
            signal.signal(number, handler)


if __name__ == "__main__":
    raise SystemExit(main())
