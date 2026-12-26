#!/usr/bin/env python3
"""Benchmark kml against peer Markdown linter CLIs."""

from __future__ import annotations

from typing import Any
import argparse
import json
import pathlib
import shutil
import sys
import tempfile

from bench_cases import COMMON_SUBSET_RULES, build_cases, discover_tools, validate_corpus, write_common_configs
from bench_process import run_case_command
from bench_report import skipped_case
from bench_summary import markdown_summary, print_summary
from bench_timing import run_fallback_case, run_hyperfine_case
from bench_validation import validate_fix_case


SCHEMA_VERSION = 1
DEFAULT_RUNS = 5
DEFAULT_WARMUP = 1


def parse_args() -> argparse.Namespace:
    if len(sys.argv) > 1 and sys.argv[1] == "run-case":
        return parse_run_case_args(sys.argv[2:])
    return parse_benchmark_args(sys.argv[1:])


def parse_benchmark_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.set_defaults(command="benchmark")
    parser.add_argument("--mode", choices=["default", "common", "all"], default="all")
    parser.add_argument("--workflow", choices=["check", "fix", "all"], default="all")
    parser.add_argument("--tools", default="kml,mado,rumdl")
    parser.add_argument("--kml", default="target/release/kml")
    parser.add_argument("--mado", default=None)
    parser.add_argument("--rumdl", default=None)
    parser.add_argument(
        "--clean-corpus",
        default="tests/fixtures/cross-tool-benchmark/clean",
    )
    parser.add_argument(
        "--dirty-corpus",
        default="tests/fixtures/cross-tool-benchmark/dirty",
    )
    parser.add_argument("--output", default="target/cross-tool-benchmark.json")
    parser.add_argument("--summary", default="target/cross-tool-benchmark.md")
    parser.add_argument("--runs", type=int, default=DEFAULT_RUNS)
    parser.add_argument("--warmup", type=int, default=DEFAULT_WARMUP)
    parser.add_argument("--no-hyperfine", action="store_true")
    return parser.parse_args(argv)


def parse_run_case_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Run one normalized benchmark case.")
    parser.set_defaults(command="run-case")
    parser.add_argument("--tool", required=True, choices=["kml", "mado", "rumdl"])
    parser.add_argument("--binary", required=True)
    parser.add_argument("--mode", required=True, choices=["default", "common"])
    parser.add_argument("--workflow", required=True, choices=["check", "fix"])
    parser.add_argument("--corpus-kind", required=True, choices=["clean", "dirty"])
    parser.add_argument("--corpus", required=True)
    parser.add_argument("--config")
    return parser.parse_args(argv)


def main() -> int:
    args = parse_args()
    if args.command == "run-case":
        return run_case_command(args)
    return benchmark_command(args)


def benchmark_command(args: argparse.Namespace) -> int:
    if args.runs <= 0:
        raise SystemExit("--runs must be positive")
    if args.warmup < 0:
        raise SystemExit("--warmup must be zero or positive")

    output_path = pathlib.Path(args.output).resolve()
    summary_path = pathlib.Path(args.summary).resolve()
    config_dir = output_path.parent / "cross-tool-benchmark-configs"
    config_dir.mkdir(parents=True, exist_ok=True)
    configs = write_common_configs(config_dir)

    selected_tools = [tool.strip() for tool in args.tools.split(",") if tool.strip()]
    tools = discover_tools(args, selected_tools)
    modes = ["default", "common"] if args.mode == "all" else [args.mode]
    workflows = ["check", "fix"] if args.workflow == "all" else [args.workflow]
    clean_corpus = pathlib.Path(args.clean_corpus).resolve()
    dirty_corpus = pathlib.Path(args.dirty_corpus).resolve()
    validate_corpus(clean_corpus, "clean")
    validate_corpus(dirty_corpus, "dirty")

    use_hyperfine = bool(shutil.which("hyperfine")) and not args.no_hyperfine
    timing_method = "hyperfine" if use_hyperfine else "fallback"

    cases: list[dict[str, Any]] = []
    with tempfile.TemporaryDirectory(prefix="kml-cross-tool-corpus-") as tmp:
        detached_clean = pathlib.Path(tmp) / "clean"
        detached_dirty = pathlib.Path(tmp) / "dirty"
        shutil.copytree(clean_corpus, detached_clean)
        shutil.copytree(dirty_corpus, detached_dirty)
        benchmark_cases = build_cases(
            tools,
            modes,
            workflows,
            detached_clean,
            detached_dirty,
            clean_corpus,
            dirty_corpus,
            configs,
        )
        for case in benchmark_cases:
            if case.tool.binary is None:
                cases.append(skipped_case(case, f"{case.tool.name} binary was not found"))
                continue
            if case.workflow == "fix" and case.tool.name == "mado":
                cases.append(skipped_case(case, "mado fix workflow is not configured"))
                continue
            fix_validation = validate_fix_case(case) if case.workflow == "fix" else None
            if use_hyperfine:
                cases.append(run_hyperfine_case(case, args.runs, args.warmup, fix_validation))
            else:
                cases.append(run_fallback_case(case, args.runs, args.warmup, fix_validation))

    report = {
        "schema_version": SCHEMA_VERSION,
        "generated_by": "scripts/bench/cross-tool-cli-benchmark.py",
        "timing_method": timing_method,
        "runs": args.runs,
        "warmup": args.warmup,
        "common_subset_rules": COMMON_SUBSET_RULES,
        "cases": cases,
    }
    output_path.parent.mkdir(parents=True, exist_ok=True)
    output_path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    summary_path.parent.mkdir(parents=True, exist_ok=True)
    summary_path.write_text(markdown_summary(report) + "\n", encoding="utf-8")
    print_summary(report, output_path, summary_path)

    required_failures = [
        case
        for case in cases
        if case["tool"] == "kml" and case["status"] not in {"measured"}
    ]
    return 1 if required_failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
