//! `&`: what a key does (pager.c `dowhatdoes`), in the words C's table of commands gives.
//! The keys are C's own by default: a frontend that binds others tells them itself.

use crate::options::pad_key;
use nethacked_data::commands::{ExtCommand, DIRECTION_KEYS, EXT_COMMANDS};
use nethacked_i18n::Messages;

use crate::events::GameEvent;
use crate::question::{AskForm, Said, Then};
use crate::world::{say, SimulationWorld};

const ESCAPE: u8 = 0x1b;

/// The keys bound after the table of commands, which has one for each.
// C: cmd.c commands_init
const MORE_KEYS: [(u8, &str); 14] = [
    (0x0c, "redraw"),
    (b'h', "help"),
    (b'j', "jump"),
    (b'k', "kick"),
    (b'l', "loot"),
    (0x0e, "annotate"),
    (b'N', "name"),
    (b'u', "untrap"),
    (b'5', "run"),
    (0xb5, "rush"),
    (b'-', "fight"),
    (0xcf, "overview"),
    (0xb2, "twoweapon"),
    (0xce, "name"),
];

/// The movement `key` is for: a letter walks, its capital runs, its control key rushes.
// C: cmd.c reset_commands, move_funcs
fn movement(key: u8) -> Option<String> {
    DIRECTION_KEYS.iter().find_map(|&(letter, way)| {
        let letter = letter as u8;
        let keys = [
            (letter, "move"),
            (letter.to_ascii_uppercase(), "run"),
            (letter & 0x1f, "rush"),
        ];
        match letter {
            // C binds the capital and the control key of the eight ways alone
            b'>' => (key == letter).then(|| "down".to_string()),
            b'<' => (key == letter).then(|| "up".to_string()),
            _ => {
                let gait = keys.iter().find(|k| k.0 == key)?.1;
                Some(format!("{gait}{}", format!("{way:?}").to_lowercase()))
            }
        }
    })
}

/// The command `key` is bound to.
// Decided (GR36-24): `&` tells of the shell, suspend and redraw as C does, though this game has
// none of them; the recorded scenes of `&` hold these lines.
// C: cmd.c cmdbind_get
fn bound(key: u8) -> Option<&'static ExtCommand> {
    let named = |name: &str| EXT_COMMANDS.iter().find(|c| c.name == name);
    if let Some(name) = movement(key) {
        return named(&name);
    }
    let more = MORE_KEYS.iter().find(|k| k.0 == key);
    match more {
        Some((_, name)) => named(name),
        None => EXT_COMMANDS.iter().rev().find(|c| c.key == Some(key)),
    }
}

/// C `cmd_from_ecname(ecname)`: the key of the command of the name under `number_pad`, as C
/// writes it, one that prints before another; `#name` for a command without a key and nothing
/// for no command.
// C: cmd.c cmd_from_ecname, cmd_from_func
pub(crate) fn cmd_from_ecname(pad: i8, ecname: &str) -> String {
    if !EXT_COMMANDS.iter().any(|c| c.name == ecname) {
        return String::new();
    }
    let numbers = pad > 0;
    // a digit counts and `-` fights with the number pad alone; C keeps the space for the last
    let skipped =
        |key: u8| !numbers && (key.is_ascii_digit() || (key == b'-' && ecname == "fight"));
    let does = |key: &u8| {
        let key = pad_key(pad, char::from(*key)).and_then(|k| u8::try_from(k).ok());
        key.and_then(bound).is_some_and(|c| c.name == ecname)
    };
    let bound = |key: &u8| !skipped(*key) && does(key);
    let mut prints = (b'!'..=b'~').filter(bound);
    // C looks from the key it bound last, which with the number pad is one of the second table
    let late = |key: &u8| numbers && MORE_KEYS.iter().any(|k| k.0 == *key);
    let prints = prints.clone().find(late).or_else(|| prints.next());
    let other = || (0..=u8::MAX).rev().find(|key| *key != b' ' && bound(key));
    match prints.or_else(other) {
        Some(key) => visctrl(key),
        None => format!("#{ecname}"),
    }
}

/// `key` as C writes it.
// C: hacklib.c visctrl
pub fn visctrl(key: u8) -> String {
    let meta = if key & 0x80 != 0 { "M-" } else { "" };
    match key & 0x7f {
        c @ 0..=0x1f => format!("{meta}^{}", char::from(c | 0x40)),
        0x7f => format!("{meta}^?"),
        c => format!("{meta}{}", char::from(c)),
    }
}

// C: cmd.c key2txt
fn key2txt(key: u8) -> String {
    match key {
        b' ' => "<space>".into(),
        ESCAPE => "<esc>".into(),
        b'\n' => "<enter>".into(),
        0x7f => "<del>".into(),
        _ => visctrl(key),
    }
}

/// The key a player typed, or named in C's way: `^X` or `M-x`. A letter that C's `char`
/// does not hold is `Err`.
fn typed_key(text: &str) -> Result<u8, char> {
    let (meta, rest) = match text.strip_prefix("M-") {
        Some(rest) if !rest.is_empty() => (0x80, rest),
        _ => (0, text),
    };
    let mut chars = rest.chars();
    let first = chars.next().unwrap_or('\n'); // Return alone
    let key = match (first, chars.next()) {
        ('^', Some('?')) => 0x7f,
        ('^', Some(c)) if c.is_ascii() => c as u8 & 0x1f,
        _ => u8::try_from(first).map_err(|_| first)?,
    };
    Ok(key | meta)
}

impl SimulationWorld {
    /// `&`: which key?
    // decided: C's `altmeta` reads the key after an Escape as one with Alt: here the key is
    // typed as a line, where `M-x` names it, and an Escape leaves
    // C: pager.c dowhatdoes
    pub(crate) fn dowhatdoes(&mut self, events: &mut Vec<GameEvent>) {
        if !std::mem::replace(&mut self.moveloop.told_once.whatdoes, true) {
            say(events, Messages::whatdoes_tip(self.locale));
        }
        let prompt = Messages::what_command(self.locale).to_string();
        self.ask(prompt, AskForm::Line, Then::WhatDoes);
    }

    /// What the key does.
    // C: pager.c dowhatdoes, dowhatdoes_core
    pub(crate) fn whatdoes_told(&mut self, said: Said, events: &mut Vec<GameEvent>) {
        let loc = self.locale;
        let key = match said {
            Said::Line(text) => typed_key(&text),
            _ => Ok(ESCAPE),
        };
        let key = match key {
            Ok(key) => key,
            Err(c) => {
                let line = Messages::no_such_command(&c.to_string(), c.into(), loc);
                return say(events, &line);
            }
        };
        let Some(does) = self.key2extcmddesc(key) else {
            let line = Messages::no_such_command(&visctrl(key), key.into(), loc);
            return say(events, &line);
        };
        if matches!(key, b'&' | b'?') {
            whatdoes_help(events);
        }
        let name = key2txt(key);
        match does.split_once('\n') {
            None => say(events, &format!("{name:<8}{does}.")),
            // `m` is told in two lines
            Some((moving, other)) => {
                say(events, &format!("{name:<8}{moving},"));
                say(events, &format!("{name:<8}{other}."));
            }
        }
    }

    /// The description of `key`.
    // C: cmd.c key2extcmddesc
    fn key2extcmddesc(&self, key: u8) -> Option<String> {
        let loc = self.locale;
        let pad = self.options.screen.number_pad;
        if key.is_ascii_digit() && pad <= 0 {
            return Some(Messages::digit_key(loc).into());
        }
        // C: cmd.c key2extcmddesc: the digits' own words under `number_pad`
        let pc_hack = pad == 2 || pad == 4;
        match (pad > 0, key) {
            (true, b'5' | 0xb5) => {
                let run = pc_hack ^ (key == 0xb5);
                return Some(Messages::pad_prefix(run, loc).into());
            }
            (true, b'0') => return Some(Messages::synonym_for_i(loc).into()),
            (true, 0xb0) if pc_hack => return Some(Messages::synonym_for_i(loc).into()),
            (true, b'n') => return Some(Messages::count_key(loc).into()),
            _ => {}
        }
        let key = u8::try_from(pad_key(pad, key.into())?).ok()?;
        if key == ESCAPE {
            return Some(Messages::escape_key(loc).into());
        }
        // C: cmd.c update_rest_on_space
        if key == b' ' {
            let rests = self.options.rest_on_space;
            return rests.then(|| format!("{} (#wait)", Messages::space_rests(loc)));
        }
        let command = bound(key)?;
        let does = Messages::command_help(command.name, command.description, loc);
        Some(match command.name {
            "#" => does,
            "reqmenu" => format!("{} (#reqmenu)", Messages::menu_prefix(loc)),
            name => format!("{does} (#{name})"),
        })
    }
}

/// The page on the keys, without its remarks.
// C: pager.c whatdoes_help
fn whatdoes_help(events: &mut Vec<GameEvent>) {
    let lines = nethacked_data::texts::help_text("keyhelp").unwrap_or_default();
    let lines = lines.iter().filter(|line| !line.starts_with('#'));
    events.push(GameEvent::Page {
        title: String::new(),
        lines: lines
            .map(|line| line.trim_start_matches([' ', '\t']).to_string())
            .collect(),
    });
}

#[cfg(test)]
#[path = "whatdoes_tests.rs"]
mod tests;
