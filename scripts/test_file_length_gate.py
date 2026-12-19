"""Negative and boundary tests for the implementation file length gate."""

import runpy
from pathlib import Path
import tempfile
import unittest


gate = runpy.run_path(str(Path(__file__).with_name("ci") / "file-length-gate.py"))


class FileLengthGateTests(unittest.TestCase):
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
