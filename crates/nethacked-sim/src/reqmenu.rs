//! The prefix `m`: which commands take it, and what is said to the others. What it
//! changes is with each command.

use nethacked_i18n::Messages;

use crate::events::GameEvent;
use crate::world::{say, SimulationWorld};

/// C `CMD_M_PREFIX`: the commands of `extcmdlist[]` that `m` may stand before, but for
/// the moves, by their names there.
// C: cmd.c extcmdlist
const TAKES_M: [&str; 36] = [
    "#",
    "?",
    "annotate",
    "apply",
    "dip",
    "down",
    "eat",
    "genocided",
    "known",
    "knownclass",
    "loot",
    "offer",
    "options",
    "optionsfull",
    "overview",
    "pay",
    "pickup",
    "quaff",
    "search",
    "seeall",
    "seeamulet",
    "seearmor",
    "seerings",
    "seetools",
    "seeweapon",
    "showgold",
    "teleport",
    "tip",
    "travel",
    "up",
    "vanquished",
    "versionshort",
    "wait",
    "wizkill",
    "wizlevelport",
    "wizwish",
];

impl SimulationWorld {
    /// What is said when `m` stands before the command `name` (C's `ef_txt`), which then
    /// does not run; `None`: it takes the prefix.
    // C: cmd.c accept_menu_prefix, rhack
    pub fn refuses_m(&self, name: &str) -> Option<String> {
        // typed: a command's name (cmd.c extcmdlist)
        (!TAKES_M.contains(&name)).then(|| Messages::no_m_prefix(name, self.locale))
    }

    /// `m` after `m`: both are forgotten.
    // C: cmd.c do_reqmenu
    pub(crate) fn do_reqmenu(&mut self, events: &mut Vec<GameEvent>) {
        say(events, Messages::double_m_prefix(self.locale));
    }
}
