//! C `getdir` with a key that is no direction: its help window, or its one line.

use crate::options::named_keys;
use nethacked_data::commands::{DIRECTION_KEYS, EXT_COMMANDS};
use nethacked_i18n::{Locale, Messages};

use super::PendingQuestion;
use crate::events::GameEvent;
use crate::monmove::flags::nodiag;
use crate::world::{say, SimulationWorld};

/// C `spkeys[NHKF_ESC]`.
const ESC: u8 = 0x1b;
/// C `wiz_only_list`: the letters of the debug mode's control keys.
const WIZ_ONLY: &str = "EFGIVW";
/// C `quitchars`: they leave a question without a word.
const QUITCHARS: &str = " \r\n\x1b";

/// The keys of the eight ways with their lines, around `.` where she stands.
// C: cmd.c show_direction_keys
fn show_direction_keys(nodiag: bool) -> [&'static str; 5] {
    match nodiag {
        true => [
            "             k",
            "             |",
            "          h- . -l",
            "             |",
            "             j",
        ],
        false => [
            "          y  k  u",
            "           \\ | /",
            "          h- . -l",
            "           / | \\",
            "          b  j  n",
        ],
    }
}

/// `dowhatdoes_core` of the control key `key`, 0 to 27: C binds the rushes to the control
/// keys of the directions.
// C: pager.c dowhatdoes_core; cmd.c key2extcmddesc, reset_commands
fn control_key_does(key: u8, locale: Locale) -> Option<String> {
    if key == ESC {
        let what = Messages::cancels_the_prompt(locale);
        return Some(format!("{:<8}{what}.", "<esc>"));
    }
    let to = DIRECTION_KEYS.iter().find(|(k, _)| *k as u8 & 0x1f == key);
    let rush = to.filter(|(k, _)| k.is_ascii_lowercase()).map(|(_, dir)| {
        let way = format!("{dir:?}").to_lowercase();
        format!("rush{way}")
    });
    let command = EXT_COMMANDS.iter().find(|c| match &rush {
        Some(name) => c.name == name,
        None => key != 0 && c.key == Some(key),
    })?;
    let what = Messages::command_help(command.name, command.description, locale);
    let shown = match key {
        b'\n' => "<enter>".to_string(),
        _ => format!("^{}", (key + b'@') as char),
    };
    Some(format!("{shown:<8}{what} (#{}).", command.name))
}

impl SimulationWorld {
    /// Whether the pending question is C's `getdir`.
    pub fn asks_direction(&self) -> bool {
        match &self.pending {
            Some(PendingQuestion::Direction(_)) => true,
            Some(PendingQuestion::Items(q)) => q.ask.asks_direction(),
            Some(PendingQuestion::Magic(q)) => q.ask.asks_direction(),
            _ => false,
        }
    }

    /// `getdir` once she typed `key`, which is no direction: whether it asks again. `trap`: it
    /// is the question of `^`. A command whose direction the frontend asks for calls it too.
    // C: cmd.c getdir
    pub fn no_direction(&mut self, key: &str, trap: bool, events: &mut Vec<GameEvent>) -> bool {
        let Some(sym) = key.chars().next().filter(|c| !QUITCHARS.contains(*c)) else {
            return false;
        };
        let help = sym == '?';
        let shown = (help || self.options.cmdassist) && {
            let msg = (!help).then(|| Messages::invalid_direction_key(self.locale));
            self.help_dir(if trap { sym } else { '\0' }, msg, events)
        };
        if !shown {
            say(events, Messages::strange_direction(self.locale));
        }
        help
    }

    /// C `help_dir(sym, spkey, msg)` for a direction prompt: the engine has no prefix that asks
    /// for one, so that `spkey` is always ESC.
    // C: cmd.c help_dir
    fn help_dir(&self, sym: char, msg: Option<&str>, events: &mut Vec<GameEvent>) -> bool {
        let loc = self.locale;
        let mut lines: Vec<String> = Vec::new();
        if let Some(msg) = msg {
            lines.extend([msg.into(), String::new()]);
        }
        // `letter` has '@', and '[' is ESC
        if sym == '@' || sym == '[' || sym.is_ascii_alphabetic() {
            let sym = sym.to_ascii_uppercase();
            let wiz_only = WIZ_ONLY.contains(sym);
            let explain = control_key_does(sym as u8 - b'@', loc);
            if let Some(explain) = explain.filter(|_| !wiz_only || self.wizard()) {
                let trying = Messages::trying_to_use_ctrl(sym, !wiz_only, loc);
                lines.extend([trying, String::new(), explain, String::new()]);
                lines.extend(Messages::hold_down_ctrl(sym, loc));
                lines.push(String::new());
            }
        }
        let nodiag = self.youmonst_data().is_some_and(nodiag);
        lines.push(Messages::valid_direction_keys(nodiag, loc).into());
        let pad = self.options.screen.number_pad;
        lines.extend(show_direction_keys(nodiag).map(|line| named_keys(pad, line, false)));
        lines.push(String::new());
        lines.extend(Messages::direction_keys_beyond(loc).map(String::from));
        if msg.is_some() {
            lines.push(String::new());
            lines.push(Messages::suppress_with_cmdassist(loc).into());
        }
        let title = String::new();
        events.push(GameEvent::Page { title, lines });
        true
    }

    /// A question that reads a direction is shown the help and stays.
    // C: cmd.c getdir
    pub(super) fn helped_to_a_direction(&mut self, key: &str) -> Option<Vec<GameEvent>> {
        if key != "?" || !self.asks_direction() {
            return None;
        }
        let mut events = Vec::new();
        self.no_direction(key, false, &mut events);
        Some(events)
    }
}
