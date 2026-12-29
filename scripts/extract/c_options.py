"""The options the engine keeps (include/optlist.h, src/options.c) and the encyclopedia and help
texts (dat/data.base and friends). Imported by c_tables.py, which writes the toml."""
import re
from pathlib import Path

# The options the engine keeps, by C's name (the plan of M8b, "Which options").
KEPT = """accessiblemsg acoustics autodescribe autodig autoopen autopickup autoquiver autounlock boulder cmdassist
confirm dropped_nopick fireassist fixinv fruit goldX help implicit_uncursed lootabc mention_decor
mention_map mention_walls mon_movement packorder paranoid_confirmation pickup_burden pickup_stolen
pickup_thrown pickup_types pile_limit price_quotes pushweapon quick_farsight rest_on_space safe_pet
safe_wait showrace sortdiscoveries sortloot sortpack sortvanquished spot_monsters tips travel verbose
whatis_coord whatis_filter whatis_menu whatis_moveskip blind deaf nudist pauper reroll legacy
catname dogname horsename bones disclose playmode scores tombstone toptenwin tutorial color dark_room
hilite_pile lit_corridor showdamage altmeta armorstatus force_invmenu hitpointbar menucolors query_menu
showvers terrainstatus weaponstatus menu_objsyms number_pad perminv_mode perm_invent statuslines
versinfo""".split()

TEXTS = ["help", "hh", "keyhelp", "opthelp", "optmenu", "history", "license"]


def split_args(text, at):
    """The top-level arguments of the macro call whose '(' is at `at`."""
    args, depth, start, i = [], 0, at + 1, at
    while i < len(text):
        c = text[i]
        if c == '"':
            i += 1
            while text[i] != '"':
                i += 2 if text[i] == "\\" else 1
        elif c in "({":
            depth += 1
        elif c in ")}":
            depth -= 1
            if not depth:
                args.append(text[start:i])
                return [" ".join(a.split()) for a in args]
        elif c == "," and depth == 1:
            args.append(text[start:i])
            start = i + 1
        i += 1
    raise ValueError("unclosed macro call")


def calls(text):
    """Every NHOPTB, NHOPTC, NHOPTP and NHOPTO of optlist.h past the macros' definitions."""
    body = text.index("NHOPTC(windowtype,")
    for m in re.finditer(r"^\s*NHOPT([BCPO])(\()", text[body - 8:], re.M):
        at = body - 8 + m.start(2)
        yield m[1], split_args(text, at), text.count("\n", 0, at) + 1


def literal(arg):
    """The value of a C string literal, adjacent ones joined; "" for a null pointer."""
    return "".join(re.findall(r'"((?:[^"\\]|\\.)*)"', arg)).replace('\\"', '"')


def min_matches(names):
    """C `determine_ambiguities`: the characters each option needs."""
    out = {}
    for a in names:
        need = 1
        for b in names:
            if a != b:
                k = 0
                while k < min(len(a), len(b)) and a[k].lower() == b[k].lower():
                    k += 1
                need = max(need, k + 1)
        out[a] = 3 if need < 3 else min(need, len(a))
    return out


def flag_bits(flag_h, prefix):
    return [{"name": n, "value": int(v, 0), "src": "include/flag.h"}
            for n, v in re.findall(rf"^#define ({prefix}_\w+)\s+(0x[0-9a-fA-F]+|\d+)", flag_h, re.M)]


def define(c, path, name):
    m = re.search(rf"^#define {name}\s+(\d+)", (c / path).read_text(), re.M)
    if not m:
        raise ValueError(f"{path}: no {name}")
    return {"name": name, "value": int(m[1]), "src": path}


def compound_defaults(c, classes):
    """C `initoptions_init` and the `do_init` of each compound option, as the text that sets it."""
    src = (c / "src" / "options.c").read_text()

    def need(pattern, where=src):
        m = re.search(pattern, where, re.S)
        if not m:
            raise ValueError(f"options.c: no {pattern}")
        return m[1]

    order = re.findall(r"(\w+)_CLASS", need(r"def_inv_order\[MAXOCLASSES\] = \{(.*?)\};"))
    paranoid = need(r"flags\.paranoia_bits = (PARANOID_PRAY.*?);")
    burden = need(r"flags\.pickup_types\[0\] = '\\0';\s*flags\.pickup_burden = (\w+);")
    levels = {"UNENCUMBERED": 0, "SLT_ENCUMBER": 1, "MOD_ENCUMBER": 2}
    unlock = need(r"flags\.autounlock = AUTOUNLOCK_(\w+);\s*return optn_ok;\s*\}\s*if \(req == do_set\)")
    letters = re.search(r'disclosure_options\[\] = "(\w+)"', (c / "src" / "decl.c").read_text())[1]
    ask = re.search(r"#define DISCLOSE_PROMPT_DEFAULT_NO\s+'(\w)'", (c / "include" / "flag.h").read_text())[1]
    top, around = need(r"flags\.end_top = (\d+);"), need(r"flags\.end_around = (\d+);")
    return {
        "disclose": " ".join(ask + letter for letter in letters),
        "playmode": need(r'wizard \? "debug" : discover \? "explore" : "(\w+)"'),
        "scores": f"{top} top/{around} around",
        "autounlock": unlock.lower().replace("_", "-"),
        "boulder": "",
        "catname": "", "dogname": "", "horsename": "",
        "fruit": need(r'\*svp\.pl_fruit\)\s*nmcpy\(svp\.pl_fruit, "([^"]*)"'),
        "packorder": "".join(classes[n.lower()] for n in order),
        "paranoid_confirmation": " ".join(re.findall(r"PARANOID_(\w+)", paranoid)).lower(),
        "pickup_burden": str(levels[burden]),
        "pickup_types": need(r"flags\.pickup_types\[0\] = '(\\0)';").replace("\\0", ""),
        "pile_limit": str(define(c, "src/options.c", "PILE_LIMIT_DFLT")["value"]),
        "sortdiscoveries": need(r"flags\.discosort = '(\w)';"),
        "sortloot": need(r"flags\.sortloot = '(\w)';"),
        "sortvanquished": str(int(need(r"flags\.vanq_sortmode = (VANQ_MLVL_MNDX);") == "VANQ_NONE")),
        "whatis_coord": {"NONE": "n"}[need(r"iflags\.getpos_coords = GPCOORDS_(\w+);")],
        # no line sets it at the start: `iflags` is zeroed, and that is GFILTER_NONE
        "whatis_filter": {"0": "n"}[re.search(r"GFILTER_NONE = (\d+),", (c / "include" / "flag.h").read_text())[1]],
        "menu_objsyms": need(r"set_menuobjsyms_flags\((\d+)\);\s*return optn_ok;"),
        # `iflags` is zeroed: the keys of letters, and InvOptNone
        "number_pad": "0", "perminv_mode": "0",
        "statuslines": need(r"iflags\.wc2_statuslines = (\d+);"),
        # this game has no branch of its own to name
        "versinfo": str(define(c, "include/flag.h", need(r"dflt = have_branch \? VI_BRANCH : (VI_NUMBER);"))["value"]),
    }


def option_tables(c, classes):
    """`options.toml`: `classes` maps C's class name to its symbol."""
    text = (c / "include" / "optlist.h").read_text()
    found, names = {}, []
    for kind, args, line in calls(text):
        name = literal(args[0]) if kind == "O" else args[0]
        names.append(name)
        if kind in "BC" and name in KEPT:
            found.setdefault(name, (kind, args, line))
    missing = set(KEPT) - set(found)
    if missing:
        raise ValueError(f"optlist.h: no {sorted(missing)}")
    mins, defaults = min_matches(dict.fromkeys(names)), compound_defaults(c, classes)
    options = []
    for name in KEPT:
        kind, a, line = found[name]
        # B: a, sec, b, c, setwhere, initval, negateok, valok, dup, alias, &flag, termp, desc
        # C: a, sec, b, c, setwhere, negateok, valok, dup, has_handler, alias, desc
        alias = a[9]
        row = {"name": name, "kind": "bool" if kind == "B" else "compound", "section": a[1],
               "default": str(a[5] == "On").lower() if kind == "B" else defaults[name],
               "flag": a[10].lstrip("&") if kind == "B" else "",
               "description": literal(a[12] if kind == "B" else a[10]),
               "negate_ok": a[6 if kind == "B" else 5] == "Yes",
               "start_only": a[4] in ("set_in_config", "set_gameview"),
               "min_match": mins[name], "alias": literal(alias), "src": f"include/optlist.h:{line}"}
        options.append(row)
    return {"options": options, **value_tables(c)}


def style_names(c):
    """`colornames[]` and `attrnames[]` of coloratt.c: the names in C's order, the aliases last."""
    src = (c / "src" / "coloratt.c").read_text()
    values = {n: int(v) for f in ("color.h", "wintype.h") for n, v in
              re.findall(r"^#define ((?:CLR|ATR)_\w+|NO_COLOR)\s+(\d+)", (c / "include" / f).read_text(), re.M)}
    out = {}
    for table, decl in (("color_names", "colornames"), ("attr_names", "attrnames")):
        body = re.search(rf"{decl}\[\] = \{{(.*?)\n\}};", src, re.S)[1]
        listed, _, aliases = body.partition("(const char *) 0")
        out[table] = [{"name": n, "value": values[v], "alias": alias, "src": "src/coloratt.c"}
                      for part, alias in ((listed, False), (aliases, True))
                      for n, v in re.findall(r'\{ "([^"]*)", (\w+) \}', part)]
    return out


def value_tables(c):
    """The values of the compound options, from the tables of options.c."""
    src = (c / "src" / "options.c").read_text()
    flag_h = (c / "include" / "flag.h").read_text()
    bits = {b["name"]: b["value"] for b in flag_bits(flag_h, "PARANOID")}
    body = re.search(r"\} paranoia\[\] = \{(.*?)\n\};", src, re.S)[1]
    paranoia = []
    for row in re.finditer(r"\{ (PARANOID_\w+|~0|0),(.*?)\}", re.sub(r"/\*.*?\*/", "", body, flags=re.S), re.S):
        a = [p for p in split_args("(" + row[2] + ")", 0)]
        mask = -1 if row[1] == "~0" else bits.get(row[1], 0)
        syn = literal(a[2])
        paranoia.append({"name": literal(a[0]), "min_len": int(a[1]), "synonym": syn,
                         "syn_len": int(a[3]), "mask": mask, "help": literal(a[4]), "src": "src/options.c"})

    def columns(decl, count):
        body = re.search(rf"{decl} = \{{(.*?)\n\}};", re.sub(r"/\*.*?\*/", "", src, flags=re.S), re.S)[1]
        body = re.sub(r"#ifdef TTY_PERM_INVENT.*?#else(.*?)#endif", r"\1", body, flags=re.S)
        rows = [split_args("(" + r + ")", 0) for r in re.findall(r"\{(.*?)\}", body, re.S)]
        return [[literal(f) for f in row[-count:]] for row in rows]

    names = {"objsym_modes": [{"name": n, "help": h, "src": "src/options.c"}
                              for n, h in columns(r"objsymvals\[\]", 2)],
             "perminv_modes": [{"name": n, "synonym": s, "help": h, "src": "src/options.c"}
                               for n, s, h in columns(r"\*perminv_modes\[\]\[3\]", 3)]}

    def strings(decl):
        body = re.search(rf"{decl}\[\](?:\[2\])? = \{{(.*?)\n\}};", src, re.S)[1]
        rows = re.findall(r'\{\s*"([^"]*)",\s*"([^"]*)"\s*\}', body)
        return [r[0] for r in rows] or re.findall(r'"([^"]*)"', body)

    lists = {t: [{"value": v, "src": "src/options.c"} for v in strings(d)]
             for t, d in (("unlock_types", "unlocktypes"), ("burden_types", r"\*burdentype"),
                          ("sortloot_types", r"\*sortltype"))}
    consts = flag_bits(flag_h, "PARANOID") + flag_bits(flag_h, "AUTOUNLOCK") + [
        define(c, "src/options.c", "PILE_LIMIT_DFLT"), define(c, "include/sym.h", "WARNCOUNT")]
    return {"paranoia": paranoia, **lists, **names, **style_names(c), "option_consts": consts}


def encyclopedia(c):
    """dat/data.base as `makedefs -d` splits it: a run of key lines, then their text lines."""
    keys, lines, entries = [], [], []

    def close():
        if keys:
            entries.append((list(keys), list(lines), first))
        keys.clear()
        lines.clear()

    first = 0
    for n, line in enumerate((c / "dat" / "data.base").read_text().split("\n")[:-1], 1):
        if line.startswith("#"):
            continue
        if line[:1] > " ":
            if lines:
                close()
            if not keys:
                first = n
            keys.append(line)
        elif keys:
            lines.append(line)
    close()
    return {"entries": [{"keys": k, "lines": t, "src": f"dat/data.base:{n}"} for k, t, n in entries]}


def help_texts(c):
    """The help files, whole (`display_file`)."""
    return {"help_texts": [{"file": f, "lines": (c / "dat" / f).read_text().split("\n")[:-1],
                            "src": f"dat/{f}"} for f in TEXTS]}
