from __future__ import annotations

from typing import Any
import hashlib
import json
import pathlib
import re
import shutil
import subprocess
import tempfile

from bench_cases import Case
from bench_process import command_for_case, isolated_cwd, isolated_env


def validate_fix_case(case: Case) -> dict[str, Any]:
    if case.tool.binary is None:
        return {"status": "skipped", "reason": "tool binary was not found"}

    source = case.source_corpus or case.corpus
    source_digest_before = directory_digest(source)
    with tempfile.TemporaryDirectory(prefix=f"kml-cross-tool-fix-validate-{case.tool.name}-") as tmp:
        workspace = pathlib.Path(tmp) / "workspace"
        shutil.copytree(case.corpus, workspace)
        workspace_digest_before = directory_digest(workspace)
        check_case = Case(
            case.tool,
            case.mode,
            "check",
            case.corpus_kind,
            workspace,
            case.config,
            case.source_corpus,
        )
        before = run_validation_command(check_case, workspace)
        fixed = run_validation_command(case, workspace)
        workspace_digest_after = directory_digest(workspace)
        after = run_validation_command(check_case, workspace)

    source_digest_after = directory_digest(source)
    before_issues = issue_count_from_output(before)
    after_issues = issue_count_from_output(after)
    workspace_changed = workspace_digest_before != workspace_digest_after
    source_changed = source_digest_before != source_digest_after
    status = "passed" if after.returncode == 0 and workspace_changed and not source_changed else "remaining_issues"
    if source_changed:
        status = "source_changed"
    elif not workspace_changed:
        status = "no_changes"

    return {
        "status": status,
        "before_check_exit_code": before.returncode,
        "fix_exit_code": fixed.returncode,
        "after_check_exit_code": after.returncode,
        "before_issues": before_issues,
        "after_issues": after_issues,
        "workspace_changed": workspace_changed,
        "source_changed": source_changed,
    }


def run_validation_command(
    case: Case,
    corpus: pathlib.Path,
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        validation_command_for_case(case, corpus),
        text=True,
        capture_output=True,
        check=False,
        env=isolated_env(),
        cwd=isolated_cwd(),
    )


def validation_command_for_case(case: Case, corpus: pathlib.Path) -> list[str]:
    command = command_for_case(case, corpus)
    if case.tool.name == "kml":
        command.extend(["--output", "json"])
    return command


def directory_digest(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    for file in sorted(path.rglob("*")):
        if not file.is_file():
            continue
        digest.update(str(file.relative_to(path)).encode())
        digest.update(b"\0")
        digest.update(file.read_bytes())
        digest.update(b"\0")
    return digest.hexdigest()


def issue_count_from_output(completed: subprocess.CompletedProcess[str]) -> int | None:
    output = completed.stdout.strip()
    if output.startswith("{"):
        payload = json.loads(output)
        count = payload["summary"]["total_issues"]
        if type(count) is not int or count < 0:
            raise ValueError("invalid summary.total_issues in benchmark output")
        return count
    combined = f"{completed.stdout}\n{completed.stderr}"
    if re.search(r"\bNo issues\b", combined) or re.search(r"\bSuccess: No issues\b", combined):
        return 0
    match = re.search(r"Found\s+(\d+)\s+(?:issues|errors)", combined)
    if match:
        return int(match.group(1))
    return None
