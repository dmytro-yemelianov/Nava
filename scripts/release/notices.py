#!/usr/bin/env python3
"""Writes the licence notices of what is linked into the released programs.

notices.py <target> <output>: the crates that `nava`, `nava-mcp` and, but for Linux,
`nava-watch` link for the target (no build, dev or proc-macro dependencies), Rust's standard library, and musl where
it is linked. Fails for a crate with no licence file and no entry in EXCEPTIONS.
"""
import html
import json
import pathlib
import re
import subprocess
import sys

PROGRAMS = ["nava", "nava-mcp"]
# Not packed for Linux: see package.sh.
WINDOW = "nava-watch"
# Crates without a licence file of their own: where their text is, from the crate's folder.
EXCEPTIONS = {
    # One repository with this project's author; its LICENSE is at the root.
    "nava-scene": "../../LICENSE",
    "nava-view": "../../LICENSE",
}
# The MIT licence of the crates over Apple's libraries: their repositories have it, or say
# MIT and no more, and their packages do not carry it.
APPLE = pathlib.Path(__file__).resolve().with_name("objc2-LICENSE.txt")
EXCEPTIONS |= dict.fromkeys(
    ["block2", "dispatch", "objc-sys", "objc2", "objc2-app-kit", "objc2-core-foundation",
     "objc2-core-graphics", "objc2-encode", "objc2-foundation", "objc2-quartz-core"],
    APPLE,
)
PREFIXES = ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE")
# A notice or a copyright line alone is not the licence.
LICENCES = ("LICENSE", "LICENCE", "COPYING", "UNLICENSE")
RULE = "=" * 78


def run(*command):
    return subprocess.run(command, check=True, capture_output=True, encoding="utf-8").stdout


def read(path):
    return path.read_text(encoding="utf-8", errors="replace").strip()


def programs(target):
    return PROGRAMS if "linux" in target else [*PROGRAMS, WINDOW]


def linked_crates(target):
    """The registry and git packages in the programs, as cargo metadata gives them."""
    meta = json.loads(
        run("cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target)
    )
    owners = [
        p["name"]
        for p in meta["packages"]
        if p["source"] is None
        and any("bin" in t["kind"] and t["name"] in programs(target) for t in p["targets"])
    ]
    tree = run(
        "cargo", "tree", "--locked", "--target", target, "--edges", "normal,no-proc-macro",
        "--prefix", "none", "--format", "{p}",
        *[arg for name in owners for arg in ("--package", name)],
    )
    linked = {(w[0], w[1].lstrip("v")) for w in map(str.split, tree.splitlines()) if w}
    crates = [p for p in meta["packages"] if p["source"] and (p["name"], p["version"]) in linked]
    return sorted(crates, key=lambda p: (p["name"], p["version"]))


def licence_files(crate):
    folder = pathlib.Path(crate["manifest_path"]).parent
    files = {f for f in folder.iterdir() if f.is_file() and f.name.upper().startswith(PREFIXES)}
    if crate["license_file"]:
        files.add(folder / crate["license_file"])
    elif not any(f.name.upper().startswith(LICENCES) for f in files):
        if crate["name"] not in EXCEPTIONS:
            sys.exit(f"notices: no licence file in {crate['name']} {crate['version']}")
        files.add(folder / EXCEPTIONS[crate["name"]])
    return sorted(files)


def standard_library():
    """Rust's own report on std and on the crates built into it, as text."""
    sysroot = pathlib.Path(run("rustc", "--print", "sysroot").strip())
    page = read(sysroot / "share" / "doc" / "rust" / "COPYRIGHT-library.html")
    page = re.sub(r"(?s)<(style|script)\b.*?</\1>", "", page)
    text = html.unescape(re.sub(r"<[^>]*>", "", page))
    return re.sub(r"\n\s*\n+", "\n\n", text).strip()


def notices(target):
    crates = linked_crates(target)
    rustc = run("rustc", "--version").strip()
    out = [
        "Third-party software in " + ", ".join(programs(target)),
        f"Target: {target}",
        "Nava's own licence is in the file LICENSE.",
        "",
        "Linked into the programs:",
        f"- Rust's standard library ({rustc}), MIT OR Apache-2.0",
    ]
    if "musl" in target:
        out.append("- musl libc, MIT")
    out += [f"- {c['name']} {c['version']}, {c['license'] or 'see its file'}" for c in crates]
    for crate in crates:
        out += ["", RULE, f"{crate['name']} {crate['version']} ({crate['license']})", RULE]
        for path in licence_files(crate):
            out += ["", f"--- {path.name}", "", read(path)]
    out += ["", RULE, f"Rust's standard library ({rustc})", RULE, "", standard_library()]
    if "musl" in target:
        musl = pathlib.Path(__file__).with_name("musl-COPYRIGHT.txt")
        out += ["", RULE, "musl libc", RULE, "", read(musl)]
    return "\n".join(out) + "\n"


if __name__ == "__main__":
    target, output = sys.argv[1:]
    pathlib.Path(output).write_bytes(notices(target).encode("utf-8"))
    print(f"notices: {output}")
