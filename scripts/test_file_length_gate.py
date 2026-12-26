"""Negative and boundary tests for the implementation file length gate."""

import runpy
import subprocess
import sys
from pathlib import Path
import tempfile
import unittest


gate = runpy.run_path(str(Path(__file__).with_name("ci") / "file-length-gate.py"))


class FileLengthGateTests(unittest.TestCase):
    def test_partial_commit_uses_only_the_index(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            def git(*args):
                subprocess.run(["git", *args], cwd=root, check=True)

            def inspect():
                return subprocess.run(
                    [sys.executable, str(Path(__file__).resolve().parent / "ci" / "file-length-gate.py"), "--staged"],
                    cwd=root, text=True, capture_output=True,
                )

            git("init", "-q")
            source = root / "two words.py"
            source.write_text("pass\n" * 200)
            git("add", ".")
            git("-c", "user.name=Test", "-c", "user.email=test@example.org",
                "-c", "commit.gpgsign=false", "-c", "core.hooksPath=.empty", "commit", "-qm", "base")
            source.write_text("pass\n" * 201)
            (root / "README.md").write_text("Docs\n")
            git("add", "README.md")
            docs = inspect()
            self.assertEqual(docs.returncode, 0, docs.stdout + docs.stderr)
            git("add", ".")
            source.write_text("pass\n" * 200)
            candidate = inspect()
            self.assertEqual(candidate.returncode, 1, candidate.stdout + candidate.stderr)
            self.assertIn("two words.py: File exceeds 200-line limit (current: 201)", candidate.stdout)

    def test_all_includes_extensionless_script_and_untracked_tests(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            (root / "scripts").mkdir()
            tracked = root / "scripts" / "openspec"
            tracked.write_text("#!/bin/sh\n" + "true\n" * 200)
            subprocess.run(["git", "add", "."], cwd=root, check=True)
            (root / "test.mts").write_text("void 0;\n" * 201)
            result = subprocess.run(
                [sys.executable, str(Path(gate["__file__"]).resolve()), "--all"],
                cwd=root, text=True, capture_output=True,
            )
            self.assertEqual(result.returncode, 1, result.stderr)
            for name in ["openspec", "test.mts"]:
                self.assertIn(f"{name}: File exceeds 200-line limit", result.stdout)

    def test_exactly_200_lines_passes(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "at_limit.py"
            path.write_text("pass\n" * 200)
            self.assertEqual(gate["violations"]([path]), [])

    def test_201_lines_fails(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "over_limit.py"
            path.write_text("pass\n" * 201)
            self.assertEqual(gate["violations"]([path]), [(path, 201)])


if __name__ == "__main__":
    unittest.main()
