"""Contract tests for the Issue #156 verification cycle runner."""

import runpy
from pathlib import Path
import sys
import tempfile
import unittest


runner = runpy.run_path(str(Path(__file__).with_name("ci") / "verification-cycle.py"))


class VerificationCycleTests(unittest.TestCase):
    def test_negative_process_status_is_signal_status(self):
        self.assertEqual(runner["status_code"](-2), 130)

    def test_failed_step_keeps_diagnostic_log_and_status(self):
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            status = runner["run_step"](
                "failed", [sys.executable, "-c", "print('diagnostic'); raise SystemExit(7)"], directory
            )
            self.assertEqual(status, 7)
            self.assertIn("diagnostic", (directory / "failed.log").read_text())

    def test_corrupt_or_missing_reports_prevent_cleanup(self):
        with tempfile.TemporaryDirectory() as temp:
            reports = Path(temp)
            for name in ("dogfood", "perf", "cross-tool"):
                (reports / f"{name}.json").write_text('{"schema_version":1}')
            with self.assertRaises(FileNotFoundError):
                runner["verify_reports"](reports)
            (reports / "cross-tool.md").write_text("Summary")
            runner["verify_reports"](reports)
            (reports / "perf.json").write_text("{")
            with self.assertRaises(ValueError):
                runner["verify_reports"](reports)

    def test_safe_remove_is_idempotent_for_missing_output(self):
        removed, detail = runner["safe_remove"](Path("/definitely/missing/verification-target"))
        self.assertTrue(removed)
        self.assertEqual(detail, "already absent")


if __name__ == "__main__":
    unittest.main()
