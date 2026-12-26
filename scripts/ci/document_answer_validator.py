from __future__ import annotations

import difflib
import pathlib
import shutil
import tempfile

from document_answer_manifest import Sample, execution_path

from kml_report import DocumentCheck, file_reports


class AnswerValidationRunner(DocumentCheck):
    def run(self, samples: list[Sample]) -> dict[str, object]:
        with tempfile.TemporaryDirectory(prefix="kml-document-answer-validation-") as raw_tmp:
            temp_root = pathlib.Path(raw_tmp)
            copied = self._copy_answers(temp_root, samples)
            paths = [path for _, path in copied]
            check_code, report = self._run_kml(paths, False)
            fix_code, _ = self._run_kml(paths, True)
            sample_reports = self._sample_reports(copied, file_reports(report))
        remaining = report["summary"]["safe_fixable_issues"]
        return {
            "summary": {
                "answer_diagnostics": sum(
                    int(item["diagnostics"]) for item in sample_reports
                ),
                "answer_fix_changes": sum(
                    1 for item in sample_reports if item["fix_changed"]
                ),
                "answer_check_exit_code": check_code,
                "answer_fix_exit_code": fix_code,
                "answer_safe_fixable_remaining": remaining,
            },
            "samples": sample_reports,
            "release_blocking_issues": self._blocking_issues(remaining, sample_reports),
        }

    def _copy_answers(
        self,
        temp_root: pathlib.Path,
        samples: list[Sample],
    ) -> list[tuple[Sample, pathlib.Path]]:
        copied: list[tuple[Sample, pathlib.Path]] = []
        for sample in samples:
            destination = execution_path(sample, temp_root, answer=True)
            shutil.copyfile(sample.answer_path, destination)
            copied.append((sample, destination))
        return copied

    def _sample_reports(
        self,
        copied: list[tuple[Sample, pathlib.Path]],
        check_reports: dict[pathlib.Path, dict[str, object]],
    ) -> list[dict[str, object]]:
        items: list[dict[str, object]] = []
        for sample, answer_copy in copied:
            diagnostics = check_reports[answer_copy.resolve()]["diagnostics"]
            actual = answer_copy.read_bytes()
            expected = sample.answer_path.read_bytes()
            fix_changed = actual != expected
            items.append({
                "id": sample.id,
                "kind": sample.kind,
                "diagnostics": len(diagnostics),
                "rules": self._rules(diagnostics),
                "fix_changed": fix_changed,
                "classification": self._classification(diagnostics, fix_changed),
                "fix_diff": [] if not fix_changed else self._diff(expected, actual),
            })
        return items

    def _rules(self, diagnostics: list[dict[str, object]]) -> list[str]:
        rules = {
            item["rule_id"]
            for item in diagnostics
            if isinstance(item.get("rule_id"), str)
        }
        return sorted(rules)

    def _classification(
        self,
        diagnostics: list[dict[str, object]],
        fix_changed: bool,
    ) -> str:
        return "valid-answer" if not diagnostics and not fix_changed else "invalid-answer"

    def _diff(self, expected: bytes, actual: bytes) -> list[str]:
        expected_lines = expected.decode("utf-8").splitlines(keepends=True)
        actual_lines = actual.decode("utf-8").splitlines(keepends=True)
        return list(difflib.unified_diff(expected_lines, actual_lines, "answer", "fixed-answer"))[
            :120
        ]

    def _blocking_issues(
        self,
        safe_fixable_remaining: int,
        sample_reports: list[dict[str, object]],
    ) -> list[str]:
        issues = []
        if safe_fixable_remaining > 0:
            issues.append(
                f"answer fixtures contain {safe_fixable_remaining} remaining safe-fixable diagnostics"
            )
        for item in sample_reports:
            if item["fix_changed"]:
                issues.append(f"{item['id']}: answer fixture changes when fixed again")
        return issues
