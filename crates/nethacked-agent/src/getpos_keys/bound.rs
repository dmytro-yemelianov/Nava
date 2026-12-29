//! Under `number_pad` the ways of the cursor go by the bindings, every other key is
//! read as typed.

use crate::command::Command;
use crate::keymap::command_for_key;
use nethacked_i18n::GetposLine;
use nethacked_sim::options::{named_keys, pad_key};
use nethacked_sim::SimulationWorld;

/// The command of a way or of a fast one that `key` is bound to, and whether it
/// is bound to the redraw of the screen. `typed`: a character the player typed;
/// an arrow, a facing or a button of the page is what it says.
// C: getpos.c getpos (movecmd, cmd_from_func(do_run), redraw_cmd)
pub(super) fn bound(w: &SimulationWorld, key: char, typed: bool) -> (Option<Command>, bool) {
    let to = match typed {
        true => pad_key(w.options.screen.number_pad, key),
        false => Some(key),
    };
    (to.and_then(command_for_key), to == Some(super::REDRAW))
}

/// The line of a key that means nothing, with the keys that walk here.
// C: getpos.c getpos, "Unknown direction" (cmd_from_func(do_move_west) etc.)
pub(super) fn unknown_key(w: &SimulationWorld, key: &str, force: bool) -> String {
    let pad = w.options.screen.number_pad;
    let ways = ['h', 'j', 'k', 'l'].map(|c| named_keys(pad, &c.to_string(), false));
    let ways = ways.each_ref().map(String::as_str);
    GetposLine::UnknownKey { key, force, ways }.text(w.locale)
}
