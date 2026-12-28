#!/usr/bin/env python3
"""X0: c_array finds an array inside a function by name and declaration; the shop tables read from C."""
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "extract"))
import c_tables as ct  # noqa: E402

SOUNDS = ct.C / "src" / "sounds.c"


@unittest.skipUnless(SOUNDS.exists(), "no C tree")
class ShopTables(unittest.TestCase):
    def test_static_in_a_block_by_declaration(self):
        body, _line = ct.c_array(SOUNDS, "const char *const zoo_msg[", static=True)
        self.assertIn("Doctor Dolittle!", body)

    def test_no_such_declaration_dies(self):
        with self.assertRaises(SystemExit):
            ct.c_array(SOUNDS, "const char *const no_msg[", static=True)

    def test_two_declarations_die(self):
        with tempfile.TemporaryDirectory() as d:
            c = Path(d) / "two.c"
            c.write_text('void f(void) { static const char *const m[] = { "a" }; }\n'
                         'void g(void) { static const char *const m[] = { "b" }; }\n')
            with self.assertRaises(SystemExit):
                ct.c_array(c, "const char *const m[", static=True)

    def test_ifdef_names_dropped(self):
        t = ct.shop_tables()
        self.assertNotIn("Nivram", [r["value"] for r in t["shktools"]])
        self.assertEqual(len(t), len(ct.SHOP_SOUND_ARRAYS))


if __name__ == "__main__":
    unittest.main()
