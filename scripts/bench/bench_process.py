from __future__ import annotations

import argparse
import atexit
from functools import cache
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

from bench_cases import Case, Tool


def run_case_command(args: argparse.Namespace) -> int:
    case = Case(
        Tool(args.tool, pathlib.Path(args.binary).resolve(), required=args.tool == "kml"),
        args.mode,
        args.workflow,
        args.corpus_kind,
        pathlib.Path(args.corpus).resolve(),
        pathlib.Path(args.config).resolve() if args.config else None,
    )
    completed = execute_case_once(case)
    if completed.returncode in expected_exit_codes(case):
        return 0
    sys.stderr.write(completed.stderr)
    sys.stderr.write(completed.stdout)
    return completed.returncode or 1


def execute_case_once(case: Case) -> subprocess.CompletedProcess[str]:
    if case.tool.binary is None:
        raise RuntimeError(f"{case.tool.name} binary is missing")
    if case.workflow == "fix":
        with tempfile.TemporaryDirectory(prefix=f"kml-cross-tool-{case.tool.name}-") as tmp:
            workspace = pathlib.Path(tmp) / "workspace"
            shutil.copytree(case.corpus, workspace)
            command = command_for_case(case, workspace)
            return subprocess.run(
                command,
                text=True,
                capture_output=True,
                check=False,
                env=isolated_env(),
                cwd=isolated_cwd(),
            )
    command = command_for_case(case, case.corpus)
    return subprocess.run(
        command,
        text=True,
        capture_output=True,
        check=False,
        env=isolated_env(),
        cwd=isolated_cwd(),
    )


def command_for_case(case: Case, corpus: pathlib.Path) -> list[str]:
    assert case.tool.binary is not None
    binary = str(case.tool.binary)
    config_args = config_args_for_tool(case)
    if case.tool.name == "kml":
        if case.workflow == "fix":
            return [binary, "check", "--fix", str(corpus), *config_args]
        return [binary, "check", str(corpus), *config_args]
    if case.tool.name == "mado":
        if case.workflow == "fix":
            raise RuntimeError("mado fix workflow is not configured")
        return [binary, *config_args, "check", str(corpus)]
    if case.tool.name == "rumdl":
        if case.workflow == "fix":
            return [binary, "check", "--fix", *config_args, str(corpus)]
        return [binary, "check", *config_args, str(corpus)]
    raise RuntimeError(f"unsupported tool: {case.tool.name}")


def config_args_for_tool(case: Case) -> list[str]:
    if case.config is None:
        return []
    if case.tool.name == "kml":
        return ["--config", str(case.config)]
    if case.tool.name == "mado":
        return ["--config", str(case.config)]
    if case.tool.name == "rumdl":
        return ["--config", str(case.config)]
    return []


def expected_exit_codes(case: Case) -> set[int]:
    if case.workflow == "check" and case.corpus_kind == "clean":
        return {0}
    if case.workflow == "check" and case.corpus_kind == "dirty":
        return {0, 1}
    if case.workflow == "fix":
        return {0, 1}
    return {0}


@cache
def isolated_directory(name: str) -> pathlib.Path:
    directory = tempfile.TemporaryDirectory(prefix=f"kml-cross-tool-{name}-")
    atexit.register(directory.cleanup)
    return pathlib.Path(directory.name)


def isolated_env() -> dict[str, str]:
    env = os.environ.copy()
    isolated_home = isolated_directory("home")
    env["HOME"] = str(isolated_home)
    env["XDG_CONFIG_HOME"] = str(isolated_home / ".config")
    return env


def isolated_cwd() -> pathlib.Path:
    return isolated_directory("cwd")


def tool_version(tool: Tool) -> str | None:
    if tool.binary is None:
        return None
    completed = subprocess.run(
        [str(tool.binary), "--version"],
        text=True,
        capture_output=True,
        check=False,
        env=isolated_env(),
        cwd=isolated_cwd(),
    )
    completed.check_returncode()
    if not completed.stdout.strip():
        raise ValueError(f"{tool.name} produced an empty version")
    return completed.stdout.strip().splitlines()[0]
