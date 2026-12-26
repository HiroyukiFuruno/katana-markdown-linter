"""Input integrity for the document and public corpus quality gates."""

import json
from pathlib import Path
from subprocess import CompletedProcess
import unittest

from scripts.ci.kml_report import parse_report


class ReportTests(unittest.TestCase):
    def setUp(self):
        self.file = dict(path="README.md", changed=False, diagnostics=[], fix_details=[])
        self.summary = dict(total_files=1, total_issues=0, safe_fixable_issues=0)
        self.report = dict(files=[self.file], summary=self.summary, errors=[])

    def parse(self, code=0):
        result = CompletedProcess(["kml"], code, json.dumps(self.report), "")
        return parse_report(result, [Path("README.md")])

    def test_clean_and_diagnostic_results(self):
        self.assertEqual(self.parse(), self.report)
        self.file["diagnostics"].append(dict(rule_id="MD001", severity="error", message="heading"))
        self.summary["total_issues"] = 1
        self.assertEqual(self.parse(1), self.report)

    def test_failed_process_or_invalid_json(self):
        with self.assertRaises(RuntimeError):
            self.parse(2)
        with self.assertRaises(json.JSONDecodeError):
            parse_report(CompletedProcess(["kml"], 0, "{", ""), [Path("README.md")])

    def test_missing_or_failed_read(self):
        self.report["errors"].append("unreadable")
        with self.assertRaises(ValueError):
            self.parse()
        del self.report["errors"]
        with self.assertRaises(ValueError):
            self.parse()

    def test_input_correspondence(self):
        for files in ([], [self.file, self.file], [dict(self.file, path="other.md")]):
            with self.subTest(files=files), self.assertRaises(ValueError):
                self.report["files"] = files
                self.parse()

    def test_incomplete_or_invalid_entries(self):
        for key, value in (("diagnostics", [{}]), ("changed", 0), ("fix_details", [None])):
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.report["files"] = [dict(self.file, **{key: value})]
                self.parse()
        del self.file["diagnostics"]
        self.report["files"] = [self.file]
        with self.assertRaises(KeyError):
            self.parse()

    def test_summary_integrity(self):
        for key, value in (("total_files", True), ("total_issues", 1), ("safe_fixable_issues", 1)):
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.report["summary"] = dict(self.summary, **{key: value})
                self.parse()
