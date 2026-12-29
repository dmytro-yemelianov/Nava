//! The options that a frontend's screen, keys and menus obey: the engine sets and keeps them.

use super::compound::atoi;
use super::set::{bad_negation, Change, SetOutcome, Store};
use super::{MenuColor, MessageType};
use nethacked_data::option_defaults as d;
use serde::{Deserialize, Serialize};

/// C `VI_NUMBER`, `VI_NAME` and `VI_BRANCH`.
// C: include/flag.h
pub const VI_NUMBER: u8 = 1;
pub const VI_NAME: u8 = 2;
pub const VI_BRANCH: u8 = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScreenOptions {
    /// `iflags.altmeta`: Escape and a key are that key with Alt.
    pub altmeta: bool,
    /// `flags.armorstatus`: the worn armor is a field of the status.
    pub armorstatus: bool,
    /// `iflags.force_invmenu`: a question for an object opens the menu of the pack.
    pub force_invmenu: bool,
    /// `iflags.wc2_hitpointbar`: the title of the status is a bar of the hit points.
    pub hitpointbar: bool,
    /// `iflags.use_menu_color`: `menu_colors` colour the menus' lines.
    pub menucolors: bool,
    /// `iflags.perm_invent`: the pack is always on the screen.
    pub perm_invent: bool,
    /// `iflags.query_menu`: a yes/no question is a menu.
    pub query_menu: bool,
    /// `flags.showvers`: the version is in the status.
    pub showvers: bool,
    /// `flags.terrainstatus`: the hero's square is a field of the status.
    pub terrainstatus: bool,
    /// `flags.weaponstatus`: the wielded weapon is a field of the status.
    pub weaponstatus: bool,
    /// `iflags.menuobjsyms`, a row of `OBJSYM_MODES`: 0 none, 1 in the heads, 2 in the entries,
    /// 3 in both, 4 in the entries of a menu without heads, 5 in the heads, or in the entries of
    /// a menu without them.
    pub menu_objsyms: u8,
    /// `number_pad`: -1 letters with `y` and `z` swapped, 0 letters, 1 digits, 2 digits as in
    /// MSDOS, 3 digits of a phone, 4 those as in MSDOS.
    pub number_pad: i8,
    /// `iflags.perminv_mode`, a row of `PERMINV_MODES`: 0 none, 1 all but gold, 2 all, 8 what is
    /// in use.
    pub perminv_mode: u8,
    /// `iflags.wc2_statuslines`: 2 or 3.
    pub statuslines: u8,
    /// `flags.versinfo`: the `VI_*` bits.
    pub versinfo: u8,
    /// C `gm.menu_colorings`, the newest first.
    pub menu_colors: Vec<MenuColor>,
    /// C `gp.plinemsg_types`, the newest first.
    pub message_types: Vec<MessageType>,
}

impl Default for ScreenOptions {
    fn default() -> Self {
        Self {
            altmeta: d::ALTMETA,
            armorstatus: d::ARMORSTATUS,
            force_invmenu: d::FORCE_INVMENU,
            hitpointbar: d::HITPOINTBAR,
            menucolors: d::MENUCOLORS,
            perm_invent: d::PERM_INVENT,
            query_menu: d::QUERY_MENU,
            showvers: d::SHOWVERS,
            terrainstatus: d::TERRAINSTATUS,
            weaponstatus: d::WEAPONSTATUS,
            menu_objsyms: d::MENU_OBJSYMS,
            number_pad: d::NUMBER_PAD,
            perminv_mode: d::PERMINV_MODE,
            statuslines: d::STATUSLINES,
            versinfo: d::VERSINFO,
            menu_colors: Vec::new(),
            message_types: Vec::new(),
        }
    }
}

impl ScreenOptions {
    /// The field of the option `name`.
    pub(super) fn flag(&mut self, name: &str) -> Option<&mut bool> {
        // typed: an option's name, options.c:489 parseoptions
        Some(match name {
            "altmeta" => &mut self.altmeta,
            "armorstatus" => &mut self.armorstatus,
            "force_invmenu" => &mut self.force_invmenu,
            "hitpointbar" => &mut self.hitpointbar,
            "menucolors" => &mut self.menucolors,
            "perm_invent" => &mut self.perm_invent,
            "query_menu" => &mut self.query_menu,
            "showvers" => &mut self.showvers,
            "terrainstatus" => &mut self.terrainstatus,
            "weaponstatus" => &mut self.weaponstatus,
            _ => return None,
        })
    }

    /// `iflags.menu_head_objsym`: a head of a menu shows the symbol of its class.
    // C: options.c set_menuobjsyms_flags
    pub fn head_symbols(&self) -> bool {
        self.menu_objsyms & 1 != 0
    }

    /// Whether an entry shows its object's symbol, in a menu with heads or without.
    // C: options.c set_menuobjsyms_flags; win/tty/wintty.c process_menu_window
    pub fn entry_symbols(&self, has_heads: bool) -> bool {
        self.menu_objsyms & 2 != 0 || (self.menu_objsyms & 4 != 0 && !has_heads)
    }

    /// The parts of the pack the permanent window shows; `None` when there is no window.
    // C: options.c can_set_perm_invent
    pub fn pack_window(&self) -> Option<u8> {
        (self.perm_invent && self.perminv_mode != 0).then_some(self.perminv_mode)
    }

    /// The value of a compound option of these, as C's menu shows it.
    // C: options.c optfn_menu_objsyms, optfn_number_pad, optfn_perminv_mode, optfn_statuslines,
    // optfn_versinfo (get_val)
    pub(super) fn value(&self, name: &str) -> Option<String> {
        // typed: an option's name, options.c:489 parseoptions
        Some(match name {
            "menu_objsyms" => self.config_value(name)?,
            "number_pad" => match self.number_pad {
                -1 => "-1=off, y & z swapped",
                1 => "1=on",
                2 => "2=on, MSDOS compatible",
                3 => "3=on, phone-style layout",
                4 => "4=on, phone layout, MSDOS compatible",
                _ => "0=off",
            }
            .into(),
            "perminv_mode" => self.pack_mode(),
            "statuslines" => self.config_value(name)?,
            "versinfo" => version_value(self.versinfo),
            _ => return None,
        })
    }

    /// What `perminv_mode` shows, and that nothing does with `perm_invent` off.
    fn pack_mode(&self) -> String {
        let text = d::PERMINV_MODES[usize::from(self.perminv_mode)].2;
        if self.perminv_mode == 0 || self.perm_invent {
            return text.into();
        }
        let text = match text.contains(" currently") {
            true => text.replacen(" currently", "", 1),
            false => text.replacen(" inventory", " invent", 1),
        };
        format!("{text} ('perm_invent' is Off)")
    }

    /// The value as the statement of a configuration file has it.
    // C: options.c optfn_* (get_cnf_val)
    pub(super) fn config_value(&self, name: &str) -> Option<String> {
        // typed: an option's name, options.c:489 parseoptions
        Some(match name {
            "menu_objsyms" => d::OBJSYM_MODES[usize::from(self.menu_objsyms)].0.into(),
            "number_pad" => self.number_pad.to_string(),
            "perminv_mode" => d::PERMINV_MODES[usize::from(self.perminv_mode)].0.into(),
            "statuslines" => self.statuslines.to_string(),
            "versinfo" => self.versinfo.to_string(),
            _ => return None,
        })
    }

    /// Whether an option that is off has to be written though that is its default: a mode of the
    /// pack's window, or a colour of the menus, turns it on.
    // C: options.c optfn_perminv_mode; coloratt.c add_menu_coloring_parsed
    pub(super) fn off_is_said(&self, name: &str) -> bool {
        // typed: an option's name, options.c:489 parseoptions
        match name {
            "perm_invent" => !self.perm_invent && self.perminv_mode != 0,
            "menucolors" => !self.menucolors && !self.menu_colors.is_empty(),
            _ => false,
        }
    }
}

/// The version's bits, their names and the text they give.
fn version_value(bits: u8) -> String {
    let parts = [
        (VI_NAME, "name"),
        (VI_BRANCH, "branch"),
        (VI_NUMBER, "number"),
    ];
    let words = parts.iter().filter(|(bit, _)| bits & bit != 0);
    let words: Vec<&str> = words.map(|w| w.1).collect();
    let text = version_text(bits, false);
    format!("{bits}: {} ({text})", words.join("+"))
}

/// What the status says of the version: the game's name and its number, each if `bits` has it;
/// the number alone when they ask only for a branch, which this game has none of.
// C: version.c status_version
pub(super) fn version_text(bits: u8, indent: bool) -> String {
    let name = bits & VI_NAME != 0;
    let number = bits & VI_NUMBER != 0 || !name;
    let words = [
        name.then_some("NetHackED"),
        number.then_some(env!("CARGO_PKG_VERSION")),
    ];
    let words: Vec<&str> = words.into_iter().flatten().collect();
    format!("{}{}", if indent { " " } else { "" }, words.join(" "))
}

/// The function of a compound option of these; false where C refuses.
pub(super) fn set(store: &mut Store, change: Change, out: &mut SetOutcome) -> bool {
    let s = &mut store.options.screen;
    // typed: an option's name, options.c:489 parseoptions
    match change.info.name {
        "menu_objsyms" => menu_objsyms(s, change, out),
        "number_pad" => number_pad(s, change, out),
        "perminv_mode" => perminv_mode(s, change, out),
        "statuslines" => statuslines(s, change, out),
        "versinfo" => versinfo(s, change, out),
        _ => false,
    }
}

/// C `!strncmpi(a, b, n)`.
fn same_start(a: &str, b: &str, n: usize) -> bool {
    let cut = |s: &str| s.bytes().take(n).collect::<Vec<u8>>();
    cut(a).eq_ignore_ascii_case(&cut(b))
}

fn illegal(name: &str, value: &str, out: &mut SetOutcome) -> bool {
    out.complain("Illegal %s parameter '%s'", &[name, value]);
    false
}

// C: options.c optfn_menu_objsyms
fn menu_objsyms(s: &mut ScreenOptions, change: Change, out: &mut SetOutcome) -> bool {
    s.menu_objsyms = match change.value {
        _ if change.negated => 0,
        None if change.alias => 2,
        None => 1,
        Some(value) if value.starts_with(|c: char| c.is_ascii_digit()) => {
            match u8::try_from(atoi(value)) {
                Ok(n) if usize::from(n) < d::OBJSYM_MODES.len() => n,
                _ => return illegal(change.info.name, value, out),
            }
        }
        Some(value) => {
            let named = |(i, (name, _)): (usize, &(&str, &str))| {
                let need = if value.len() >= 4 {
                    value.len()
                } else {
                    name.len()
                };
                same_start(name, value, need)
                    // typed: the other spelling of options.c optfn_menu_objsyms
                    || i == 5 && value.eq_ignore_ascii_case("one-or-the-other")
            };
            let found = d::OBJSYM_MODES.iter().enumerate().position(named);
            found.unwrap_or(0) as u8
        }
    };
    true
}

// C: options.c optfn_number_pad
fn number_pad(s: &mut ScreenOptions, change: Change, out: &mut SetOutcome) -> bool {
    let Some(value) = change.value else {
        s.number_pad = 1;
        return true;
    };
    match atoi(value) {
        mode @ -1..=4 if mode != 0 || value.starts_with('0') => s.number_pad = mode as i8,
        _ => return illegal(change.info.name, value, out),
    }
    true
}

// C: options.c optfn_perminv_mode
fn perminv_mode(s: &mut ScreenOptions, change: Change, out: &mut SetOutcome) -> bool {
    let name = change.info.name;
    let Some(value) = change.value else {
        if change.negated {
            (s.perminv_mode, s.perm_invent) = (0, false);
        } else {
            out.complain("Missing parameter for '%s'", &[change.opts]);
        }
        return true;
    };
    if change.negated {
        bad_negation(name, out);
        return false;
    }
    let means = |(i, row): (usize, &(&str, &str, &str))| {
        let n = value.len();
        let digit = value.chars().next().and_then(|c| c.to_digit(10));
        !row.0.is_empty()
            && (same_start(value, row.0, n)
                || same_start(value, row.1, n)
                || digit == Some(i as u32))
    };
    let found = d::PERMINV_MODES.iter().enumerate().position(means);
    (s.perminv_mode, s.perm_invent) = (found.unwrap_or(0) as u8, found.is_some());
    if found.is_none() {
        out.complain("Unknown %s parameter '%s'", &[name, value]);
    }
    found.is_some()
}

// C: options.c optfn_statuslines
fn statuslines(s: &mut ScreenOptions, change: Change, out: &mut SetOutcome) -> bool {
    let Some(value) = change.value else {
        out.complain("Missing parameter for '%s'", &[change.opts]);
        let line = "'%s:%s' is invalid; must be 2 or 3";
        out.complain(line, &[change.info.name, ""]);
        return false;
    };
    match atoi(value) {
        lines @ 2..=3 => s.statuslines = lines as u8,
        _ => {
            let line = "'%s:%s' is invalid; must be 2 or 3";
            out.complain(line, &[change.info.name, value]);
            return false;
        }
    }
    true
}

// C: options.c optfn_versinfo
fn versinfo(s: &mut ScreenOptions, change: Change, out: &mut SetOutcome) -> bool {
    let name = change.info.name;
    let Some(value) = change.value else {
        out.complain("Missing parameter for '%s'", &[change.opts]);
        let line = "'%s' requires a value; defaulting to %s";
        out.complain(line, &[name, &VI_NUMBER.to_string()]);
        return false;
    };
    match atoi(value) {
        bits @ 1..=7 => s.versinfo = bits as u8,
        _ => {
            let line = "'%s' must be one of 1, 2, 4, or the sum of two or all three of those";
            out.complain(line, &[name]);
            return false;
        }
    }
    true
}
