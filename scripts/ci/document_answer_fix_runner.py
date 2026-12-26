from __future__ import annotations

import difflib
import pathlib
import shutil
import tempfile
import time

from kml_report import DocumentCheck, file_reports
from document_answer_validator import AnswerValidationRunner
from document_answer_manifest import Manifest, Sample, execution_path

SCHEMA_VERSION = 1
FIX_PASSES = 3


def evaluate_fix_passes(expected: bytes, outputs: list[bytes]) -> list[str]:
    """Check each fix result against the reviewed answer and its prior pass."""
    issues: list[str] = []
    previous: bytes | None = None
    for pass_number, output in enumerate(outputs, start=1):
        if output != expected:
            issues.append(f"fix pass {pass_number} differs from answer fixture")
        if previous is not None and output != previous:
            issues.append(f"fix pass {pass_number} changed output after the previous pass")
        previous = output
    return issues


class DocumentAnswerRunner(DocumentCheck):
    def __init__(self, manifest: Manifest, config: pathlib.Path, command: list[str]) -> None:
        self.manifest = manifest
        super().__init__(config, command)

    def run(self) -> dict[str, object]:
        started = time.perf_counter()
        with tempfile.TemporaryDirectory(prefix="kml-document-answer-") as raw_tmp:
            temp_root = pathlib.Path(raw_tmp)
            copied = self._copy_inputs(temp_root)
            paths = [path for _, path in copied]
            exit_codes = []
            fix_reports = []
            pass_outputs = []
            for _ in range(FIX_PASSES):
                code, report = self._run_kml(paths, fix=True)
                exit_codes.append(code)
                fix_reports.append(report)
                pass_outputs.append({path.resolve(): path.read_bytes() for path in paths})
            _, final_check_report = self._run_kml(paths, fix=False)
            sample_reports = self._sample_reports(copied, fix_reports[0], pass_outputs)
        answer_validation = AnswerValidationRunner(self.config, self.command).run(
            self.manifest.samples,
        )
        safe_fixable_remaining = final_check_report["summary"]["safe_fixable_issues"]
        blocking = self._blocking_issues(sample_reports, answer_validation, safe_fixable_remaining)
        return {
            "schema_version": SCHEMA_VERSION,
            "manifest": str(self.manifest.path),
            "config": str(self.config),
            "summary": {
                "total": len(self.manifest.samples),
                "public": self._kind_count("public"),
                "original": self._kind_count("original"),
                "mismatches": sum(1 for item in sample_reports if not item["matched"]),
                "answer_diagnostics": answer_validation["summary"]["answer_diagnostics"],
                "answer_fix_changes": answer_validation["summary"]["answer_fix_changes"],
                "answer_safe_fixable_remaining": answer_validation["summary"][
                    "answer_safe_fixable_remaining"
                ],
                "kml_exit_code": exit_codes[0],
                "fix_pass_exit_codes": exit_codes,
                "safe_fixable_remaining": safe_fixable_remaining,
                "answer_check_exit_code": answer_validation["summary"][
                    "answer_check_exit_code"
                ],
                "answer_fix_exit_code": answer_validation["summary"]["answer_fix_exit_code"],
                "elapsed_ms": round((time.perf_counter() - started) * 1000, 3),
            },
            "samples": sample_reports,
            "answer_validation": answer_validation["samples"],
            "release_blocking_issues": blocking,
        }

    def _kind_count(self, kind: str) -> int:
        return sum(1 for item in self.manifest.samples if item.kind == kind)

    def _copy_inputs(self, temp_root: pathlib.Path) -> list[tuple[Sample, pathlib.Path]]:
        copied: list[tuple[Sample, pathlib.Path]] = []
        for sample in self.manifest.samples:
            destination = execution_path(sample, temp_root)
            shutil.copyfile(sample.input_path, destination)
            copied.append((sample, destination))
        return copied

    def _sample_reports(
        self,
        copied: list[tuple[Sample, pathlib.Path]],
        report: dict[str, object],
        pass_outputs: list[dict[pathlib.Path, bytes]],
    ) -> list[dict[str, object]]:
        indexed = file_reports(report)
        items: list[dict[str, object]] = []
        for sample, fixed_path in copied:
            file_report = indexed[fixed_path.resolve()]
            outputs = [snapshot[fixed_path.resolve()] for snapshot in pass_outputs]
            expected = sample.answer_path.read_bytes()
            items.append(self._sample_report(sample, outputs, expected, file_report))
        return items

    def _sample_report(
        self,
        sample: Sample,
        outputs: list[bytes],
        expected: bytes,
        file_report: dict[str, object],
    ) -> dict[str, object]:
        actual = outputs[-1]
        convergence_issues = evaluate_fix_passes(expected, outputs)
        matched = actual == expected and not convergence_issues
        return {
            "id": sample.id,
            "kind": sample.kind,
            "source": f"{sample.source_repository}:{sample.source_path}",
            "matched": matched,
            "rules": self._rules(file_report),
            "classification": "matched" if matched else "bug-candidate",
            "fix_passes": len(outputs),
            "converged": not any("changed output" in issue for issue in convergence_issues),
            "convergence_issues": convergence_issues,
            "diff": [] if matched else self._diff(expected, actual),
        }

    def _rules(self, file_report: dict[str, object]) -> list[str]:
        rules = set()
        for key in ["diagnostics", "fix_details"]:
            for item in file_report[key]:
                rules.add(item["rule_id"])
        return sorted(rules)

    def _diff(self, expected: bytes, actual: bytes) -> list[str]:
        expected_lines = expected.decode("utf-8").splitlines(keepends=True)
        actual_lines = actual.decode("utf-8").splitlines(keepends=True)
        return list(difflib.unified_diff(expected_lines, actual_lines, "answer", "actual"))[:120]

    def _blocking_issues(
        self,
        sample_reports: list[dict],
        answer_validation: dict,
        safe_fixable_remaining: int,
    ) -> list[str]:
        issues = []
        for item in sample_reports:
            if not item["matched"] and not item["convergence_issues"]:
                issues.append(f"{item['id']}: fixed output differs from answer fixture")
            for convergence_issue in item["convergence_issues"]:
                issues.append(f"{item['id']}: {convergence_issue}")
        if safe_fixable_remaining > 0:
            issues.append(
                f"kml check found {safe_fixable_remaining} remaining safe-fixable diagnostics"
            )
        issues.extend(answer_validation["release_blocking_issues"])
        return issues
