#!/usr/bin/env python3
"""Oracle kit: record C traces of the scenarios in scripts/oracle/scenarios.

usage: record.py <scenario>...      record these into tests/oracle/traces
       record.py --all              record every scenario
       record.py --check <trace>... check that traces parse; print their shape

Run scripts/oracle/build.sh first. The trace format is in
tests/oracle/README.md; the script format in scripts/oracle/README.md.
"""
import argparse
import calendar
import hashlib
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import stateline  # noqa: E402
import levels  # noqa: E402
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import nhversion as nhv  # noqa: E402  (the one place that names the C version)

KIT = Path(__file__).resolve().parent
SCENARIOS = KIT / "scenarios"
# NETHACKED_OUT: write traces and tables under this folder instead of tests/oracle
# (coverage.sh does, so that a coverage run changes no stored trace)
OUT = Path(os.environ.get("NETHACKED_OUT", KIT.parent.parent / "tests" / "oracle"))
TRACES = OUT / "traces"
GRAMMAR = OUT / "grammar"
C_SRC = nhv.tree(KIT.parent.parent)
ORACLE = Path(os.environ.get("NETHACKED_ORACLE",
                             Path.home() / ".cache" / "nethacked-oracle"))
PLAY = ORACLE / "play"
HOME_DIR = ORACLE / "home"
DRIVER = ORACLE / "driver"
LOGS = ORACLE / "logs"
CAP = 200 * 1024

OPTIONS = ("!autopickup,!legacy,!splash_screen,!news,!mail,"
           "!timed_delay,!tutorial,number_pad:0,toptenwin")
META = {"role": "Valkyrie", "race": "human", "gender": "female",
        "align": "neutral", "runs": "1", "timeout": "30", "log": "",
        "until": "", "lua": "", "cap": "200", "retry": "12", "want": "", "table": "",
        "from": "", "min": "1", "state": "", "turns": "", "calls": "",
        "pet": "none", "options": "", "seed": "", "now": "", "plainlevel": "", "nowizard": "", "keep": "", "reseed": "",
        "levels": "", "nodebug": "", "splevtype": "", "themerm": "", "themermfill": "", "endgame": "", "magic": "", "names": "", "forms": "", "fruit": None,
        "end": "", "record": "", "bones": "", "playmode": "", "asktutorial": ""}
# the clock of every recording (`@now` chooses another): 2026-12-13 12:00 UTC.
# Phase of the moon 1 (calendar.c phase_of_the_moon: 0 new, 4 full), not a
# Friday 13th, day (night() is hour < 6 or > 21): the clock is fixed, so none of
# these depends on the day of a recording
DEFAULT_NOW = "2026-12-13T12:00"
# O1 (M8c): the traces of an end (`@end`), apart: the Rust replays glob traces/*.trace
# and do not play them yet (card O2)
END = "end"
# the functions the kit wraps for `@calls` (oraclestate.h orc_call_on)
CALLS = {"mfndpos", "set_apparxy", "m_move", "postmov", "dog_move", "m_dowear",
         "mon_wield_item", "mpickstuff", "onscary", "makemon", "newcham",
         "mon_arrive", "u_collide_m", "mnexto",
         # O7: the attack code (orcattack.h)
         "mattacku", "hitmu", "mattackm", "mdamagem", "mhitm_knockback",
         "dobuzz", "zhitm", "zhitu", "explode", "m_throw", "thitu", "ohitmon",
         "steal", "doseduce", "castmu", "find_defensive", "use_defensive",
         "find_offensive", "use_offensive", "find_misc", "use_misc", "tactics",
         "cutworm", "worm_move", "erode_obj", "destroy_items", "resist",
         # O8: wave 2 (E1, C1, C2, W1, Y1, L1)
         "gulpmu", "gazemu", "gulpmm", "gazemm", "expels", "passive",
         "passivemm", "passiveum", "buzzmu", "msummon", "demon_talk",
         "summonmu", "were_change", "new_were", "were_summon", "strategy",
         "intervene", "resurrect", "worm_nomove"}
# the environment a driver run sees: nothing else gets in (the user's name, the
# time zone, the locale, other tools' variables)
# HOME is the kit's own empty folder: with NETHACKOPTIONS that is not a file name C
# still reads the default file, found through HOME (cfgfiles.c rcfile, :309)
KEEP_ENV = ("PATH", "TMPDIR", "LLVM_PROFILE_FILE", "NH_ORACLE_TABLE")
# the steps of newgame() whose draws a trace keeps; any other step keeps one
# `draws <n>` line, so a startup trace stays small
KEEP_STEPS = {"init_objects", "makedog", "u_init_inventory_attrs",
              "u_init_skills_discoveries"}
STATE = ["St", "Dx", "Co", "In", "Wi", "Ch", "hp", "hpmax", "pw", "pwmax",
         "xl", "exp", "dlvl", "nutrition", "moves", "luck", "encumbrance"]
HEADER = (["scenario", "role", "race", "gender", "align"] + STATE
          + ["setup", "debug_flags"])
ATTRS = {"strength": "St", "dexterity": "Dx", "constitution": "Co",
         "intelligence": "In", "wisdom": "Wi", "charisma": "Ch"}
ENCUMBRANCE = ["Unencumbered", "Burdened", "Stressed", "Strained",
               "Overtaxed", "Overloaded"]
PROBE_KEYS = {"hp": "hp", "hpmax": "hpmax", "pw": "pw", "pwmax": "pwmax",
              "xl": "xl", "depth": "dlvl", "nutrition": "nutrition",
              "moves": "moves"}
BODY_RE = re.compile(
    r"^(rng \S+\(-?\d+(,-?\d+)?\)=-?\d+ @\S+ \S+:\d+"
    r"|(msg|ask|menu|win)( .*)?|cmd (key|ext|line|yn|pickrow|pick|mklv|mkmon|makedog|hungry|monset|trapset|maketrap|set|jump|beside|crowd|alone|identify)( .*)?"
    r"|probe .*|step \S+ ident=\d+|draws \d+"
    # O1 (M8a): an imagined word (orcword.h)
    r'|word [a-z_]+ "(\\.|[^"\\])*"( code=.)? @ \w+\(\S+:\d+\)'
    r"|(level|sq|mon|mongone|hero|vitals|call|poss|ret|seen|achieved|known)( .*)?)$")


class RecordError(Exception):
    pass


class WantMiss(RecordError):
    """The game ran but `@want` did not match: the only failure that takes the
    next seed. Any other RecordError (a watchdog, a `!!` line) fails the recording."""


def profiles():
    """The coverage counter files so far (`LLVM_PROFILE_FILE`, coverage.sh), or none."""
    pat = os.environ.get("LLVM_PROFILE_FILE")
    return set(Path(pat).parent.glob("*.profraw")) if pat else set()


def drop_profiles(before):
    for f in profiles() - before:
        f.unlink()


# the `@` lines that need no value: written bare, they are on
SWITCHES = ("state", "turns", "plainlevel", "nowizard", "reseed", "levels", "nodebug",
            "endgame", "magic", "names", "forms", "end", "asktutorial")


def setup_text(lua):
    """The setup file `lua`.lua with its libraries, comments left out."""
    path = SCENARIOS / f"{lua}.lua"
    text = include_libs(path.read_text()) if path.exists() else ""
    text = re.sub(r"--\[\[.*?\]\]", "", text, flags=re.S)
    lines = (ln.strip() for ln in text.splitlines())
    return [ln for ln in lines if ln and not ln.startswith("--")]


def bones_source(name):
    """The trace whose bones scenario `name` begins with (`@bones TRACE`), or ""."""
    m = re.search(r"^@bones\s+(\S+)", (SCENARIOS / f"{name}.script").read_text(), re.M)
    return m.group(1) if m else ""


def script_hash(name):
    """What a trace of scenario `name` was made from: the script without its
    comments and its `@want`, and the setup files it loads."""
    script = [ln.strip() for ln in (SCENARIOS / f"{name}.script").read_text().splitlines()]
    script = [ln for ln in script
              if ln and not ln.startswith(";") and ln.split(" ")[0] != "@want"]
    own = next((ln.split()[1] for ln in script if ln.startswith("@lua ")), name)
    setups = [own] + [ln[4:].strip() for ln in script if ln.startswith("run ")]
    parts = script + [ln for lua in setups if lua != "-" for ln in setup_text(lua)]
    src = bones_source(name)
    if src:  # O1 (M8c): the bones come from that scenario's game
        parts.append(script_hash(scenario_of(src)))
    records = [ln.split()[1] for ln in script if ln.startswith("@record ")]
    parts += [(SCENARIOS / "records" / r).read_text() for r in records]
    return hashlib.sha256("\n".join(parts).encode()).hexdigest()[:16]


def expand(name, path):
    """Read a .script file: return (metadata, driver items). `@lua X` names
    the setup file when it is not the scenario's own."""
    meta, items = dict(META), []
    for raw in path.read_text().splitlines():
        line = raw.strip()
        if not line or line.startswith(";"):
            continue
        if line.startswith("@"):
            key, _, value = line[1:].partition(" ")
            meta[key] = value.strip() or ("1" if key in SWITCHES else "")
        else:
            items += expand_line(meta["lua"] or name, line)
    return meta, items


def expand_line(name, line):
    """One script line as driver items (setup, run, probe, keys, repeat);
    `name` is the setup file's."""
    if line == "setup":
        return ["key #", "ext wizloadlua", f"line {name}.lua"]
    if line.startswith("run "):
        return ["key #", "ext wizloadlua", f"line {line[4:].strip()}.lua"]
    if line == "line":  # an empty answer to a getlin prompt
        return ["line "]
    if line == "cprobe":  # O1 (M8c): a probe without the debug mode's Lua
        return ["mark probe", "probe", "key ^X", "mark probe-end"]
    if line == "probe":
        return ["mark probe", "key #", "ext wizloadlua", "line probe.lua",
                "key ^X", "mark probe-end"]
    if line.startswith("keys "):
        return [f"key {c}" for c in line[5:]]
    if line.startswith("repeat "):
        _, count, inner = line.split(" ", 2)
        return expand_line(name, inner) * int(count)
    return [line]


def epoch_of(text):
    """`@now`: seconds since 1970 as a number, or UTC `YYYY-MM-DD[THH:MM[:SS]]`."""
    text = text.strip() or DEFAULT_NOW
    if re.fullmatch(r"\d+", text):
        return int(text)
    m = re.fullmatch(r"(\d{4})-(\d\d)-(\d\d)(?:[T ](\d\d):(\d\d)(?::(\d\d))?)?", text)
    if not m:
        raise RecordError(f"@now {text}: seconds or YYYY-MM-DDTHH:MM (UTC)")
    y, mo, d, h, mi, sec = (int(g or 0) for g in m.groups())
    return calendar.timegm((y, mo, d, h, mi, sec))


def name_seed(name):
    """The default seed of a trace: 32 bits of the SHA-256 of its name (the
    same on every platform, not Python's randomised `hash`)."""
    return int.from_bytes(hashlib.sha256(name.encode()).digest()[:4], "big")


def seed_of(meta, trace, run, attempt):
    """The seed of a recording: `@seed n` (+1000 for each further run of a
    scenario with `@runs`) or the one made from the trace's name; each
    retry of `@want` and `@retry` takes the next."""
    if meta["seed"]:
        base = int(meta["seed"]) + (run - 1) * 1000
    else:
        base = name_seed(trace)
    return base + attempt


def check_calls(meta, name):
    unknown = [c for c in meta["calls"].split() if c not in CALLS]
    if unknown:
        raise RecordError(f"{name}: @calls {' '.join(unknown)}: the kit wraps only "
                          + " ".join(sorted(CALLS)))


def debug_flags(lua_text):
    """mongen and hunger as the last nh.debug_flags call that names them sets them."""
    out = []
    for flag in ("mongen", "hunger"):
        m = re.findall(rf"\b{flag}\s*=\s*(true|false)", lua_text)
        out.append(f"{flag}={'off' if m and m[-1] == 'false' else 'on'}")
    return " ".join(out)


def c_strings(path, decl):
    """Every string literal of the C array `decl` in `path`, read from the
    source with c_tables.c_array, in order."""
    sys.path.insert(0, str(KIT.parent / "extract"))
    import c_tables  # noqa: E402
    body, _ = c_tables.c_array(Path(path), decl)
    body = re.sub(r"/\*.*?\*/", "", body, flags=re.S)
    return re.findall(r'"((?:[^"\\]|\\.)*)"', body)


# the word lists of C's grammar (objnam.c); decl as c_array finds it
GRAMMAR_LISTS = ["Japanese_items[]", "wrp[]", "special_subjs[]", "one_off[]",
                 "as_is[]", "already_plural[]", "ch_k[]", "no_men[]",
                 "no_man[]", "compounds[]", "spellings[]"]


def grammar_words():
    """Monster names (include/monsters.h NAM and NAMS) then the word lists."""
    mons = (C_SRC / "include" / "monsters.h").read_text()
    words = []
    for m in re.finditer(r"MON\(\s*NAMS?\(([^)]*)\)", mons):
        words += re.findall(r'"([^"]*)"', m.group(1))
    for decl in GRAMMAR_LISTS:
        words += c_strings(C_SRC / "src" / "objnam.c", decl)
    return list(dict.fromkeys(words))


def lua_string(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def generated_libs():
    words = grammar_words()
    old, seen = [], set()
    cases = GRAMMAR / "cases.jsonl"
    if cases.exists():
        import json
        for ln in cases.read_text().splitlines():
            arg = json.loads(ln)["args"][0]
            if arg not in seen:
                seen.add(arg)
                old.append(arg)
    return {"grammar_old": "local old = {\n"
            + "".join(f"  {lua_string(w)},\n" for w in old) + "}\n",
            "grammar_words": "local words = {\n"
            + "".join(f"  {lua_string(w)},\n" for w in words) + "}\n"}


def include_libs(text):
    """Paste scenarios/lib/<x>.lua where a file says `--@include <x>`: the
    wizard-mode Lua sandbox has no dofile."""
    def lib(m):
        path = SCENARIOS / "lib" / f"{m.group(1)}.lua"
        return path.read_text() if path.exists() else generated_libs()[m.group(1)]
    return re.sub(r"^--@include (\w+)$", lib, text, flags=re.M)


_LUA = {}  # (SCENARIOS, PLAY) -> ({name: text}, {name: (mtime_ns, size) as this process wrote it})


def sync_lua():
    """PLAY holds the scenarios' *.lua and no other. There are thousands, so a process writes each one once
    and again only when its stat changed: rewriting all of them took most of a recording."""
    if (SCENARIOS, PLAY) not in _LUA:
        _LUA[SCENARIOS, PLAY] = ({p.name: include_libs(p.read_text()) for p in SCENARIOS.glob("*.lua")}, {})
    want, done = _LUA[SCENARIOS, PLAY]

    def stamp(p):
        s = p.stat()
        return s.st_mtime_ns, s.st_size
    kept = set()
    for old in PLAY.glob("*.lua"):
        if old.name in done and stamp(old) == done[old.name]:
            kept.add(old.name)
        else:
            old.unlink()
    for name, text in want.items():
        if name not in kept:
            (PLAY / name).write_text(text)
            done[name] = stamp(PLAY / name)


def reset_playground(name, meta, bones=None):
    for pattern in ("*wizard.*", "?lock.*", "save/*", "bon*"):
        for p in PLAY.glob(pattern):
            p.unlink()
    for f in ("record", "logfile", "xlogfile", "livelog", "perm"):
        (PLAY / f).write_text("")
    sync_lua()
    shutil.copy(KIT / "probe.lua", PLAY / "probe.lua")
    if meta["record"]:  # O1 (M8c): the score list the game begins with
        text = (SCENARIOS / "records" / meta["record"]).read_text()
        (PLAY / "record").write_text(text.replace("@UID@", str(os.getuid())))
    for file, data in (bones or {}).items():
        (PLAY / file).write_bytes(data)


def option_name(option):
    """The name in one option of NETHACKOPTIONS: without `!`, `no` and its value."""
    name = option.strip().split(":")[0].split("=")[0]
    return re.sub(r"^(!|no-?)+(?!$)", "", name)


def merged_options(fixed, extra):
    """The fixed options without those that `@options` (O1, M8b) names, then
    `@options`: C reads the list right to left and reports a compound option
    given twice, so the kit's own value must not be there."""
    named = {option_name(o) for o in extra.split(",") if o.strip()}
    kept = [o for o in fixed.split(",") if option_name(o) not in named]
    out = kept + ([o for o in extra.split(",")] if extra.strip() else [])
    # 5.0.1 reads `mention_decor` a second time, after the tutorial's question (allmain.c moveloop), from the
    # environment string its first parse cut at the first comma: only the option that stands first survives
    out.sort(key=lambda o: option_name(o) != "mention_decor")
    return ",".join(out)


def bones_files():
    return {p.name: p.read_bytes() for p in sorted(PLAY.glob("bon*"))}


def source_bones(meta):
    """O1 (M8c): play the game that `@bones TRACE` names again, with the seed
    its stored trace records, and return the bones files it left."""
    path = TRACES / END / f"{meta['bones']}.trace"
    name = scenario_of(meta["bones"])
    seed = re.search(r"^# seed: (\d+)$", path.read_text(), re.M) if path.exists() else None
    if not name or not seed:
        raise RecordError(f"@bones {meta['bones']}: record it first")
    src_meta, src_items = expand(name, SCENARIOS / f"{name}.script")
    run_driver(name, meta["bones"], src_meta, src_items, int(seed.group(1)))
    found = bones_files()
    if not found:
        raise RecordError(f"@bones {meta['bones']}: that game left no bones")
    return found


def end_header(meta):
    """O1 (M8c): what the game left in the playground, as header lines: the
    score list, the extended log and the bones files. The uid is 0."""
    out = []
    uid = os.getuid()
    for file, key in (("record", "record"), ("xlogfile", "xlog")):
        for n, ln in enumerate((PLAY / file).read_text().splitlines(), 1):
            ln = ln.replace(f"uid={uid}\t", "uid=0\t")
            f = ln.split(" ")
            if key == "record" and len(f) > 11 and f[10] == str(uid):
                f[10] = "0"
                ln = " ".join(f)
            out.append(f"# {key}-{n}: {ln}".rstrip())
    out += [f"# bones-left: {name}" for name in bones_files()]
    if meta["bones"]:
        out.append(f"# bones-from: {meta['bones']}")
    if meta["record"]:
        out.append(f"# record-from: {meta['record']}")
    return out


def run_driver(name, trace, meta, items, seed=None, bones=None):
    """Run one scenario in C; return the raw log lines."""
    if not DRIVER.exists():
        raise RecordError(f"no driver at {DRIVER}; run scripts/oracle/build.sh")
    LOGS.mkdir(parents=True, exist_ok=True)
    reset_playground(name, meta, bones)
    script, log = LOGS / f"{trace}.script", LOGS / f"{trace}.log"
    script.write_text("\n".join(items) + "\n")
    if meta["pet"] not in ("dog", "cat", "none"):
        raise RecordError(f"@pet {meta['pet']}: dog, cat or none")
    # O1 (M7b): `ask` leaves a part of the character to C's own menus
    opts = ",".join([f"pettype:{meta['pet']}", OPTIONS]
                    + [f"{k}:{meta[k]}" for k in CHARACTER if meta[k] != "ask"])
    if meta["fruit"] is not None:  # O1 (M8a): `@fruit NAME`, `\x01` escapes
        opts += ",fruit:" + meta["fruit"].encode().decode("unicode_escape")
    opts = merged_options(opts, meta["options"])
    if meta["asktutorial"]:  # O1 (M8c): unset, so that C asks
        opts = ",".join(o for o in opts.split(",") if option_name(o) != "tutorial")
    mode = {"": ["-D"], "explore": ["-X"], "normal": []}.get(meta["playmode"])
    if mode is None:
        raise RecordError(f"@playmode {meta['playmode']}: explore or normal")
    check_calls(meta, name)
    # a clean environment, a fixed clock in UTC and one seed for both generators
    env = {k: os.environ[k] for k in KEEP_ENV if k in os.environ}
    shutil.rmtree(HOME_DIR, ignore_errors=True)
    HOME_DIR.mkdir(parents=True)
    env.update(HOME=str(HOME_DIR), NETHACKOPTIONS=opts, NH_RNGLOG=str(log),
               NH_DRIVER_TIMEOUT=meta["timeout"], TZ="UTC", LC_ALL="C",
               NH_ORACLE_NOW=str(epoch_of(meta["now"])),
               NH_ORACLE_SEED=str(name_seed(trace) if seed is None else seed))
    if meta["log"] == "start":
        env["NH_RNGLOG_ON"] = "1"
    # the state lines of a monster trace (oraclestate.h)
    if meta["state"] or meta["turns"] or meta["calls"]:
        env["NH_ORACLE_STATE"] = "1"
    if meta["turns"]:
        env["NH_ORACLE_TURNS"] = "1"
    if meta["plainlevel"]:  # O1: C's rooms without themed rooms (README)
        env["NH_ORACLE_PLAINLEVEL"] = (meta["plainlevel"]
                                       if meta["plainlevel"] in ("topologize", "fill") else "1")
    if meta["nowizard"]:  # O1: no debug mode in the recorded part (README)
        env["NH_ORACLE_NOWIZARD"] = "1"
    if meta["endgame"]:  # O1 (M6c): the `level endgame` and `level bubbles` lines
        env["NH_ORACLE_ENDGAME"] = "1"
    if meta["magic"]:  # O1 (M7a): spells, skills and the form in the hero's line
        env["NH_ORACLE_MAGIC"] = "1"
    if meta["names"]:  # K1 (M8e): the `known` line of the names she knows
        env["NH_ORACLE_NAMES"] = "1"
    if meta["forms"]:  # O1 (M7c): the state of forms, steeds and tools in the hero's line
        env["NH_ORACLE_FORMS"] = "1"
    if any(meta[k] == "ask" for k in CHARACTER):
        env["NH_ORACLE_CHOOSE"] = "1"
    if meta["calls"]:
        env["NH_ORACLE_CALLS"] = ",".join(meta["calls"].split())
    env.update(levels.env(meta))
    done = subprocess.run([str(DRIVER), str(script), "-u", "Oracle"] + mode,
                          cwd=PLAY, env=env, stdin=subprocess.DEVNULL,
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                          timeout=int(meta["timeout"]) + 15)
    lines = log.read_text(errors="replace").splitlines() if log.exists() else []
    bad = [ln for ln in lines if ln.startswith("!!")]
    if done.returncode != 0 or bad:
        raise RecordError(f"driver exit {done.returncode}: "
                          f"{'; '.join(bad) or 'see ' + str(log)}")
    return lines


def split_log(lines, from_start=False):
    """Return (probes, body): probe sections, each flagged `after` when it
    ends the recording, and the logged lines. With `@log start` logging is
    on from process start, so the first probe is the header's."""
    probes, body, probe, logging = [], [], None, False
    for ln in lines:
        if ln == "=== mark probe":
            probe = []
        elif ln == "=== mark probe-end":
            after = bool(probes) if from_start else (logging or bool(body))
            probes.append((probe, after))
            probe = None
        elif ln == "=== log on":
            logging = True
        elif ln == "=== log off":
            logging = False
        elif probe is not None:
            probe.append(ln)
        elif logging and not ln.startswith("==="):
            body.append(ln)
    return probes, body


# pline (pline.c vpline) shortens a message over 255 characters to its first
# characters, `...` and its last 3; a probe line with that cut lost fields
CUT_RE = re.compile(r"\.\.\..{0,3}$")


def check_probe_cut(ln):
    """Fail on a probe line C's pline cut (the text is `probe ...`, so a
    message of 255 characters is 7 less here)."""
    if ln.startswith("probe ") and len(ln) >= 240 and CUT_RE.search(ln):
        raise RecordError(f"probe line cut by pline at {len(ln)} characters "
                          f"(print fewer fields or split it): {ln[:60]}...")


# C's `impossible()` prints an address (`del_light_source: ... id=0x1032...`),
# which differs from run to run; the trace keeps the line without it.  Only a
# message is rewritten: the `flag=` and `info=` of an mfndpos line are
# numbers of the same shape (mfndpos.h NOTONL is 0x200000).
POINTER = re.compile(r"\b0x[0-9a-f]{6,}\b")


def body_line(ln):
    """Turn a raw log line into a trace line."""
    if ln.startswith("msg @probe "):
        out = "probe " + ln[len("msg @probe "):].rstrip()
        check_probe_cut(out)
        return out
    if ln.startswith("rng "):
        m = re.match(r"rng \d+ (\S+=-?\d+) @(\S+)(?: (\S+:\d+))?", ln)
        if not m:
            raise RecordError(f"bad rng line: {ln}")
        # the kit renames a wrapped function to <name>_real: the draw is C's
        return f"rng {m.group(1)} @{re.sub('_real$', '', m.group(2))} {m.group(3) or '?:0'}"
    if ln.startswith("msg "):
        return POINTER.sub("0x?", ln.rstrip())
    return ln.rstrip()


def read_probe(lines):
    """Hero state from the probe message and the ^X menu."""
    state, outside = {}, {}
    for ln in lines:
        text = ln.split(" ", 1)[1] if " " in ln else ""
        if text.startswith(("probe ", "@probe ")):  # O1 (M8c): `cprobe`
            kvs = dict(kv.split("=") for kv in text.split()[1:])
            if "enc" in kvs:  # ^X outside the debug mode tells neither
                outside = {"luck": kvs["uluck"],
                           "encumbrance": ENCUMBRANCE[int(kvs["enc"])]}
            text = text.lstrip("@")
            for k, v in (kv.split("=") for kv in text[6:].split()):
                if k in PROBE_KEYS:
                    state[PROBE_KEYS[k]] = v
            continue
        m = re.search(r"Your (\w+) is (\S+?)\.?(?:\s|$)", text)
        if m and m.group(1) in ATTRS:
            state[ATTRS[m.group(1)]] = m.group(2)
        if m := re.search(r"(\d+) experience points?\b", text):
            state["exp"] = m.group(1)
        if "Your luck is zero" in text:
            state["luck"] = "0"
        elif m := re.search(r"lucky \((-?\d+)\)", text):
            state["luck"] = m.group(1)
        if m := re.search(r"You are (\w+) <", text):
            if m.group(1).capitalize() in ENCUMBRANCE:
                state["encumbrance"] = m.group(1).capitalize()
    if any(re.search(r"hit di(ce|e)\b", ln) for ln in lines):
        state.setdefault("exp", "0")  # a polymorphed hero's ^X tells no experience
    state = {**outside, **state}
    missing = [k for k in STATE if k not in state]
    if missing:
        raise RecordError(f"probe did not give {', '.join(missing)}")
    return state


def collapse_steps(body, extra=frozenset()):
    """Keep the draws of the steps in KEEP_STEPS; give each other `step`
    line one `draws <n>` line, then the step's non-draw lines."""
    out, slot, count = [], None, 0
    for ln in body:
        if ln.startswith("step "):
            if slot is not None:
                out[slot] = f"draws {count}"
            out.append(ln)
            keep = ln.split()[1] in KEEP_STEPS | extra
            slot, count = (None, 0) if keep else (len(out), 0)
            if slot is not None:
                out.append("")
        elif slot is not None and ln.startswith("rng "):
            count += 1
        else:
            out.append(ln)
    if slot is not None:
        out[slot] = f"draws {count}"
    return out


CHARACTER = ("role", "race", "gender", "align")


def chosen_character(meta, lines):
    """The header's character where the script left it to C (`random` or
    `ask`): the one the driver noted."""
    if not any(meta[k] in ("ask", "random") for k in CHARACTER):
        return {}
    for ln in lines:
        if ln.startswith("=== chosen "):
            return dict(zip(CHARACTER, ln.split(" ", 2)[2].split("/")))
    raise RecordError("the driver noted no chosen character")


def build_trace(trace, name, meta, lines, seed=0):
    broken = [ln for ln in lines if "Lua error" in ln and ln.startswith("msg")]
    if broken and not meta.get("allow_lua_error"):
        raise RecordError(f"C reports a Lua error: {broken[0][:120]}")
    probes, body = split_log(lines, meta["log"] == "start")
    lua = meta["lua"] or name
    starts = [p for p, after in probes if not after]
    if not starts:
        raise RecordError("no probe before 'log on'")
    head = {"scenario": trace, "role": meta["role"], "race": meta["race"],
            "gender": meta["gender"], "align": meta["align"],
            "setup": "none" if lua == "-" else f"{lua}.lua",
            "debug_flags": "mongen=on hunger=on" if lua == "-" else
            debug_flags(include_libs((SCENARIOS / f"{lua}.lua").read_text()))}
    head.update(read_probe(starts[-1]))
    head.update(chosen_character(meta, lines))
    header = [f"# {k}: {head[k]}" for k in HEADER]
    # O6: the seed and the clock of the recording, so that it can be made again
    header += [f"# seed: {seed}", f"# now: {epoch_of(meta['now'])}"]
    if meta["end"]:
        header += end_header(meta)
    if meta["options"]:  # O1 (M8b): the replay gives these to the new game
        header.append(f"# options: {meta['options']}")
    header.append(f"# script-hash: {script_hash(name)}")
    ends = [p for p, after in probes if after]
    if ends:
        end = read_probe(ends[-1])
        header += [f"# end-{k}: {end[k]}" for k in STATE]
    out = collapse_steps([body_line(ln) for ln in body], set(meta["keep"].split()))
    # a level trace is never cut: record() keeps its draws as hashes instead
    cap = 1 << 30 if meta["levels"] else int(meta["cap"]) * 1024
    return cap_trace(header, out, cap)


# the `cmd` lines that go on with a command: its answers, and the key after a prefix
ANSWER_CMDS = tuple(f"cmd {w}" for w in ("yn ", "pick ", "pickrow ", "line ", "ext "))
ANSWER_CMDS += ("cmd key \\\\n",)
PREFIX_CMD = re.compile(r"cmd key ([mFGg]|\d)$")


def whole_commands(body, n):
    """How many of the first `n` lines of `body` end with a whole command: up to
    the start of the last command that begins at or before line `n`; `n` where
    none begins there (a startup trace has no `cmd` line)."""
    end, prefixed = n, False
    for i, ln in enumerate(body[:n + 1]):
        if ln.startswith("cmd "):
            if not (prefixed or ln == "cmd line" or ln.startswith(ANSWER_CMDS)):
                end = i
            prefixed = PREFIX_CMD.match(ln) is not None
    return end


def cap_trace(header, body, cap=CAP):
    text = "\n".join(header + body) + "\n"
    full = len(text.encode())
    if full <= cap:
        return text
    header = header + [f"# truncated: the full trace was {full} bytes; "
                       f"this file keeps the first {cap // 1024} KB"]
    size, kept = len(("\n".join(header) + "\n").encode()), []
    for ln in body:
        size += len(ln.encode()) + 1
        if size > cap:
            break
        kept.append(ln)
    kept = body[:whole_commands(body, len(kept))]
    return "\n".join(header + kept) + "\n"


def record_grammar(name, meta, items):
    """Run grammar-dump.lua in C and write one JSON case per probe line, in
    the dice table's format: {"fn", "args", "ok"}."""
    import json
    lines = run_driver(name, name, meta, items)
    cases = []
    for ln in lines:
        if ln.startswith("msg @probe g\t"):
            fn, arg, out = ln[len("msg @probe g\t"):].split("\t", 2)
            cases.append({"fn": fn, "args": [arg], "ok": out})
    if not cases:
        raise RecordError("grammar-dump printed no cases")
    GRAMMAR.mkdir(parents=True, exist_ok=True)
    path = GRAMMAR / "cases.jsonl"
    # the rows of the file stay as they are, in order (object appearances are
    # shuffled per game, so a new run cannot repeat them); new ones follow
    old = path.read_text() if path.exists() else ""
    have = {(c["fn"], c["args"][0]) for c in map(json.loads, old.splitlines())}
    new = [c for c in cases if (c["fn"], c["args"][0]) not in have]
    text = old + "".join(json.dumps(c, ensure_ascii=False) + "\n" for c in new)
    path.write_text(text)
    print(f"cases.jsonl {len(have) + len(new)} cases ({len(new)} new), "
          f"{len(text.encode())} bytes")


TABLES = {"sight": ("sight", ".sight"), "names": ("names", ".names"),
          "mondata": ("mondata", ".tsv"), "mhitm": ("mhitm", ".rows")}


def record_table(name, meta, items):
    """Run a scenario whose `table` item makes the C driver write a table
    (sight, names, mondata) to $NH_ORACLE_TABLE; keep it in
    tests/oracle/<kind>/<name>.<ext>, its state lines checked."""
    import tempfile
    kind, ext = TABLES[meta["table"]]
    out = Path(tempfile.mkdtemp(prefix="oracle-table-")) / "table"
    os.environ["NH_ORACLE_TABLE"] = str(out)
    try:
        run_driver(name, name, meta, items)
    finally:
        os.environ.pop("NH_ORACLE_TABLE", None)
    if not out.exists():
        raise RecordError(f"{name}: the driver wrote no table")
    text = out.read_text()
    for n, ln in enumerate(text.splitlines(), 1):
        if ln.split(" ", 1)[0] in stateline.TAGS:
            try:
                stateline.parse(ln)
            except ValueError as e:
                raise RecordError(f"{name}:{n}: {e}: {ln[:80]}")
    dest = OUT / kind
    dest.mkdir(parents=True, exist_ok=True)
    (dest / f"{name}{ext}").write_text(text)
    print(f"{kind}/{name}{ext} {len(text.encode())} bytes")


def record(name):
    path = SCENARIOS / f"{name}.script"
    if not path.exists():
        raise RecordError(f"no scenario {path}")
    meta, items = expand(name, path)
    if meta["table"] == "grammar":
        return record_grammar(name, meta, items)
    if meta["table"] == "dungeon":
        return levels.dungeon_table(sys.modules[__name__], name, meta, items)
    if meta["table"] in TABLES:
        return record_table(name, meta, items)
    runs = int(meta["runs"])
    first = int(meta["from"] or 1)
    # `@from N` numbers the traces from N and leaves the files of that name
    # alone: a lane may pin them, and a re-record rolls a new hero. With
    # `@until`, it keeps `@min` traces, the last one the first that matches.
    # Without `@from` the old files are removed first and every run is kept.
    legacy = not meta["from"]
    traces = TRACES / END if meta["end"] else levels.folder(meta, TRACES)
    bones = source_bones(meta) if meta["bones"] else None
    if legacy:
        for old in traces.glob(f"{name}*.trace"):
            if re.fullmatch(rf"{re.escape(name)}(-\d\d)?\.trace", old.name):
                old.unlink()
    traces.mkdir(parents=True, exist_ok=True)
    until = re.compile(meta["until"], re.M) if meta["until"] else None
    texts, hit = [], None
    for i in range(1, runs + 1):
        trace = name if runs == 1 else f"{name}-{i:02d}"
        for attempt in range(int(meta["retry"])):
            profiles_before = profiles()
            try:
                seed = seed_of(meta, trace, i, attempt)
                text = build_trace(trace, name, meta,
                                   run_driver(name, trace, meta, items, seed,
                                              **({"bones": bones} if bones else {})),
                                   seed)
                if meta["want"] and not re.search(meta["want"], subject_of(text), re.M | re.S):
                    raise WantMiss(f"no match for @want {meta['want']}")
                break
            except RecordError as err:
                # `@reseed`: a game in which C asks what the script does not answer is no attempt
                other_prompt = bool(meta["reseed"]) and str(err).startswith("driver exit 3:")
                if not (isinstance(err, WantMiss) or other_prompt):
                    raise
                # a rejected attempt is no stored trace: its coverage counters go too
                drop_profiles(profiles_before)
                if attempt + 1 == int(meta["retry"]):
                    raise
        matched = bool(until and until.search(body_of(text)))
        if not until or legacy:
            texts.append(text)
            hit = text if matched else hit
            if matched:
                break
        elif matched:
            hit = hit or text
        elif len(texts) < int(meta["min"]) - 1:
            texts.append(text)
        if not legacy and hit and len(texts) >= int(meta["min"]) - 1:
            break
    if until and not hit:
        raise RecordError(f"{runs} runs, none matches @until {meta['until']}")
    if until and not legacy:
        texts.append(hit)
    for k, text in enumerate(texts):
        n = first + k
        trace = name if runs == 1 else f"{name}-{n:02d}"
        text = re.sub(r"^# scenario: .*$", f"# scenario: {trace}", text,
                      count=1, flags=re.M)
        if meta["levels"]:  # after @want, which reads the draws
            text = levels.compact(text, int(meta["cap"]) * 1024)
        (traces / f"{trace}.trace").write_text(text)
        print(f"{trace}.trace {len(text.encode())} bytes")


def body_of(text):
    """A trace without its header. `@want` is searched here only: the header
    names the scenario and the race, and a want that matched them never missed."""
    return "\n".join(ln for ln in text.splitlines() if not ln.startswith("#"))


def subject_of(text):
    """The part of a trace that `@want` is searched in. The replay of a magic
    trace ends where C's debug hero outlives her death (oracle/turns.rs), so
    its subject must come before that."""
    body = body_of(text)
    if " spells=[" not in body:
        return body
    return body.split("\nmsg OK, so you don't die.", 1)[0]


def check(path):
    """Parse one trace; return its shape (header keys, line kinds)."""
    keys, kinds = [], {}
    for n, ln in enumerate(path.read_text().splitlines(), 1):
        if ln.startswith("# "):
            m = re.match(r"# ([\w-]+): (.*)$", ln)
            if not m or kinds:
                raise RecordError(f"{path.name}:{n}: bad header line")
            keys.append(m.group(1))
        elif BODY_RE.match(ln):
            kind = ln.split(" ", 1)[0]
            if kind in stateline.TAGS:
                try:
                    stateline.parse(ln)
                except ValueError as e:
                    raise RecordError(f"{path.name}:{n}: {e}: {ln[:80]}")
            kinds[kind] = kinds.get(kind, 0) + 1
        else:
            raise RecordError(f"{path.name}:{n}: bad body line: {ln}")
    missing = [k for k in HEADER if k not in keys]
    if missing:
        raise RecordError(f"{path.name}: header lacks {', '.join(missing)}")
    return keys, kinds


def scenario_of(trace_name):
    """The scenario script a trace comes from: `door-open-03` is `door-open`'s."""
    for cand in (trace_name, re.sub(r"-\d\d$", "", trace_name)):
        if (SCENARIOS / f"{cand}.script").exists():
            return cand
    return None


def check_subject(path):
    """Fail when a stored trace lacks what its scenario's `@want` names: the
    trace must show its subject (the recorder keeps only such a recording)."""
    name = scenario_of(path.stem)
    if name is None:
        return
    meta, _ = expand(name, SCENARIOS / f"{name}.script")
    if meta["want"] and not re.search(meta["want"], subject_of(path.read_text()),
                                      re.M | re.S):
        raise RecordError(f"{path.name}: lacks its subject, @want {meta['want']}")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("names", nargs="*")
    ap.add_argument("--all", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if args.check:
        bad = 0
        for p in args.names:
            try:
                keys, kinds = check(Path(p))
                check_subject(Path(p))
            except RecordError as e:
                bad += 1
                print(f"{e}", file=sys.stderr)
                continue
            print(f"{Path(p).name}: ok, {len(keys)} header keys, "
                  + " ".join(f"{k}={v}" for k, v in sorted(kinds.items())))
        return 1 if bad else 0
    names = (sorted(p.stem for p in SCENARIOS.glob("*.script"))
             if args.all else args.names)
    failed = []
    for name in names:
        try:
            record(name)
        except (RecordError, subprocess.TimeoutExpired) as e:
            failed.append(name)
            print(f"{name}: FAILED: {e}", file=sys.stderr)
    if failed:
        print(f"failed: {' '.join(failed)}", file=sys.stderr)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
