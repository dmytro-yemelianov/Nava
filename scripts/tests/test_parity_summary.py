#!/usr/bin/env python3
"""Tests for scripts/parity-summary.py on a scratch table."""
import importlib.util
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "parity-summary.py"
spec = importlib.util.spec_from_file_location("parity_summary", SCRIPT)
ps = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ps)

HEAD = "## A\n\n| Feature | C | Status | Evidence |\n|---|---|---:|---|\n"


class ParitySummaryTests(unittest.TestCase):
    def count(self, rows):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "area.md"
            path.write_text(HEAD + rows, encoding="utf-8")
            return ps.count(path)

    def test_an_escaped_or_quoted_pipe_splits_nothing(self):
        for key in (r"`\|` perminv", "`|` perminv", r"a \| b"):
            self.assertEqual(ps.cells(f"| {key} | x.c | y |"), [key, "x.c", "y"])
            got = self.count(f"| {key} | x.c | ✅ PRESENT | - |\n")
            self.assertEqual(got[0][1]["PRESENT"], 1, key)

    def test_a_stray_backtick_does_not_join_cells(self):
        for key in (r"a (`\``)", r"`\` known / `` ` `` class"):
            self.assertEqual(ps.cells(f"| {key} | x.c | ✅ PRESENT | `y` |"), [key, "x.c", "✅ PRESENT", "`y`"])

    def test_a_row_without_a_status_is_an_error(self):
        for row in ("| a | x.c | done | - |\n", "| a | x.c |\n", "| status line | x.c | | - |\n"):
            with self.assertRaisesRegex(SystemExit, "area.md:5: a row without a status"):
                self.count(row)

    def test_section_rows_and_other_tables_are_not_rows(self):
        rows = "| **B** |  |  |  |\n| a | x.c | ❌ MISSING | - |\n\n## C\n\n| What | Count |\n|---|---|\n| x | 1 |\n"
        self.assertEqual(self.count(rows), [("B", {"PRESENT": 0, "PARTIAL": 0, "MISSING": 1, "UNSURE": 0})])


if __name__ == "__main__":
    unittest.main()
