#!/usr/bin/env python3
"""Move the C line numbers of `@want` and `@until` in the scenarios to another C tree.

usage: remap.py <old tree> [<new tree>]     (new: the tree scripts/nhversion.py names)

A pattern names a line of C (`@fpostfx eat\\.c:2598\\b`). Each `<file>.c:<line>` is moved by the diff of
the two files; a line that changed has no answer and is printed for a hand to decide. Run it once, when the
port's C moves (docs/workflow.md, "A new version of NetHack").
"""
import re
import sys
from pathlib import Path

KIT = Path(__file__).resolve().parent
sys.path[:0] = [str(KIT), str(KIT.parent)]
from coverage import line_map  # noqa: E402
import nhversion as nhv  # noqa: E402

# a whole line number; without `\b`, `\n`, `\)` or the end after it, it is the start of several (`pickup\.c:220`)
LINE = re.compile(r"(\w+)(\\?\.c:)(\d+)(\\[bn)]|$)?")


def main(argv):
    old = Path(argv[0])
    new = Path(argv[1]) if len(argv) > 1 else nhv.tree(KIT.parents[1])
    maps, lost, moved = {}, [], 0
    for script in sorted((KIT / "scenarios").glob("*.script")):
        def move(m):
            nonlocal moved
            name, line = m[1] + ".c", int(m[3])
            if name not in maps:
                a, b = old / "src" / name, new / "src" / name
                maps[name] = line_map(a, b) if a.is_file() and b.is_file() else {}
            got = maps[name].get(line) if m[4] is not None else None
            if got is None:
                lost.append(f"{script.stem}: {name}:{line}")
                return m[0]
            moved += got != line
            return f"{m[1]}{m[2]}{got}{m[4]}"
        text = script.read_text()
        out = re.sub(r"^@(?:want|until) .*$", lambda ln: LINE.sub(move, ln[0]), text, flags=re.M)
        if out != text:
            script.write_text(out)
    print(f"{moved} line numbers moved")
    for x in lost:
        print(f"no line: {x}")


if __name__ == "__main__":
    main(sys.argv[1:])
