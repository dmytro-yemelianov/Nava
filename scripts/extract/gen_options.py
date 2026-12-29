"""The Rust of the options (options.toml) and of the packed texts (encyclopedia.toml,
help_texts.toml). Imported by gen_rust.py."""
import zlib

# C's type of each compound option's default, and how its text becomes it.
COMPOUND_TYPES = {
    "autounlock": ("u8", lambda v, c: str(c["AUTOUNLOCK_" + v.upper().replace("-", "_")])),
    "paranoid_confirmation": ("u32", lambda v, c: str(sum(c["PARANOID_" + w.upper()] for w in v.split()))),
    "pickup_burden": ("u8", lambda v, c: v),
    "pile_limit": ("u32", lambda v, c: v),
    "sortvanquished": ("u8", lambda v, c: v),
    "sortdiscoveries": ("char", lambda v, c: f"'{v}'"),
    "sortloot": ("char", lambda v, c: f"'{v}'"),
    "whatis_coord": ("char", lambda v, c: f"'{v}'"),
    "whatis_filter": ("char", lambda v, c: f"'{v}'"),
    "menu_objsyms": ("u8", lambda v, c: v),
    "number_pad": ("i8", lambda v, c: v),
    "perminv_mode": ("u8", lambda v, c: v),
    "statuslines": ("u8", lambda v, c: v),
    "versinfo": ("u8", lambda v, c: v),
}


def rs(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def flag(b):
    return "true" if b else "false"


def render_options(t, header):
    consts = {c["name"]: c["value"] for c in t["option_consts"]}
    out = header + "\nuse crate::option_info::{OptionInfo, ParanoiaName};\n\n"
    for c in t["option_consts"]:
        ty = {"WARNCOUNT": "u8", "PILE_LIMIT_DFLT": "u32"}.get(
            c["name"], "u32" if c["name"].startswith("PARANOID") else "u8")
        out += f"/// C `{c['name']}` ({c['src']}).\npub const {c['name']}: {ty} = {c['value']};\n"
    for o in t["options"]:
        v, name = o["default"], o["name"]
        if name == "boulder":  # no symbol of its own: `None`
            continue
        if o["kind"] == "bool":
            ty, value, what = "bool", v, f" (C `{o['flag']}`)"
        else:
            ty, make = COMPOUND_TYPES.get(name, ("&str", lambda v, c: rs(v)))
            value, what = make(v, consts), ""
        out += f"/// The default of the option `{name}`{what}.\npub const {name.upper()}: {ty} = {value};\n"
    out += "\n/// The options the engine keeps, in the order of the plan (include/optlist.h).\npub static OPTION_INFO: &[OptionInfo] = &[\n"
    for o in t["options"]:
        out += (f"    OptionInfo {{ name: {rs(o['name'])}, compound: {flag(o['kind'] != 'bool')}, section: {rs(o['section'])}, "
                f"description: {rs(o['description'])}, negate_ok: {flag(o['negate_ok'])}, start_only: {flag(o['start_only'])}, "
                f"min_match: {o['min_match']}, alias: {rs(o['alias'])} }},\n")
    out += "];\n\n/// C `paranoia[]` (src/options.c).\npub static PARANOIA: &[ParanoiaName] = &[\n"
    for p in t["paranoia"]:
        out += (f"    ParanoiaName {{ name: {rs(p['name'])}, min_len: {p['min_len']}, synonym: {rs(p['synonym'])}, "
                f"syn_len: {p['syn_len']}, mask: {p['mask'] & 0xFFFFFFFF}, help: {rs(p['help'])} }},\n")
    out += "];\n"
    for name in ("unlock_types", "burden_types", "sortloot_types"):
        out += f"\n/// C `{name.replace('_', '')}[]` (src/options.c).\npub static {name.upper()}: &[&str] = &["
        out += ", ".join(rs(r["value"]) for r in t[name]) + "];\n"
    out += "\n/// C `objsymvals[]` (src/options.c): the name and what it does.\npub static OBJSYM_MODES: &[(&str, &str)] = &["
    out += ", ".join(f"({rs(r['name'])}, {rs(r['help'])})" for r in t["objsym_modes"]) + "];\n"
    out += ("\n/// C `perminv_modes[]` (src/options.c): the name, the other one and what is shown; empty for no mode.\n"
            "pub static PERMINV_MODES: &[(&str, &str, &str)] = &[")
    out += ", ".join(f"({rs(r['name'])}, {rs(r['synonym'])}, {rs(r['help'])})" for r in t["perminv_modes"]) + "];\n"
    for name, decl in (("color_names", "colornames"), ("attr_names", "attrnames")):
        out += (f"\n/// C `{decl}[]` (src/coloratt.c): the name, its value, and whether it is only another name.\n"
                f"pub static {name.upper()}: &[(&str, u8, bool)] = &[")
        out += ", ".join(f"({rs(r['name'])}, {r['value']}, {flag(r['alias'])})" for r in t[name]) + "];\n"
    return out


def pack(entries, help_texts):
    """The texts as one raw deflate stream: each file after a line of a form feed and its name; the
    encyclopedia as data.base lays it out, keys at the margin."""
    parts = ["\fdata.base"]
    for e in entries:
        parts += e["keys"] + e["lines"]
    for h in help_texts:
        parts += ["\f" + h["file"]] + h["lines"]
    z = zlib.compressobj(9, zlib.DEFLATED, -15)
    return z.compress(("\n".join(parts) + "\n").encode()) + z.flush()


def write_pack(path, blob, check):
    """Writes the packed texts, or says whether they are stale: compared unpacked, since two zlib
    builds may pack one text differently."""
    if not check:
        path.write_bytes(blob)
        return True
    return path.exists() and zlib.decompress(path.read_bytes(), -15) == zlib.decompress(blob, -15)
