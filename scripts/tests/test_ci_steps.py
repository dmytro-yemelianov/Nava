#!/usr/bin/env python3
"""Every file of scripts/tests/ runs in a step of CI: ten ran in none, and one of them failed for a day unseen."""
import re
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import ci_steps  # noqa: E402

WORKFLOWS = [ROOT / ".github" / "workflows" / n for n in ("lean_action_ci.yml", "porting_tools.yml")]


class EveryTestHasAStep(unittest.TestCase):
    def test_every_test_file_is_run_by_a_step(self):
        run = {name for w in WORKFLOWS for s in ci_steps.steps(w)
               for name in re.findall(r"scripts/tests/(test_\w+\.py)", s["cmd"])}
        have = {p.name for p in (ROOT / "scripts" / "tests").glob("test_*.py")}
        self.assertEqual(sorted(have - run), [], "a test file that no CI step runs")
        self.assertEqual(sorted(run - have), [], "a CI step that runs a missing file")


if __name__ == "__main__":
    unittest.main()
