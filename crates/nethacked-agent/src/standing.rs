//! The permanent inventory window (`perm_invent`; C `win/tty/wintty.c`, the `ttyinv_` half):
//! what stands in each of its places. The frontends lay it out and find the room.

use nethacked_i18n::Messages;

use crate::arms::worn::in_use;
use crate::getobj::carried_ids;
use crate::session::AgentSession;

/// The window's lines, its left side and then its right.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Standing {
    /// One place each, `""` for a free one.
    pub slots: Vec<String>,
    /// The places of one side; with what is in use only, a side grows with the room.
    pub side: Option<usize>,
    /// How often `|` has scrolled it; a frontend takes it modulo its own pages.
    pub page: usize,
}

impl AgentSession {
    /// The window's places, `None` when `perm_invent` asks for no window.
    // C: wintty.c ttyinv_add_menu, selector_to_slot, ttyinv_render
    pub fn standing(&self) -> Option<Standing> {
        // C: wintype.h InvShowGold (2) and InvInUse (8) of `perminv_mode`
        let mode = self.world().options.screen.pack_window()?;
        let (gold, used) = (mode & 2 != 0, mode & 8 != 0);
        let w = self.world();
        let pack = carried_ids(w);
        let side = (!used).then_some(if gold { 27 } else { 26 });
        let mut slots = vec![String::new(); side.map_or(0, |side| 2 * side)];
        let rows = self.inventory_rows();
        let mut money = false;
        for row in rows.iter().filter(|row| !row.heading) {
            let Some(letter) = row.letter.as_deref().and_then(|l| l.chars().next()) else {
                continue;
            };
            money |= letter == '$';
            let line = format!("{letter} - {}", bare(&row.text));
            if used {
                let id = row.index.and_then(|i| pack.get(i));
                if id.is_some_and(|&id| in_use(w, id)) {
                    slots.push(line);
                }
                continue;
            }
            if let Some(slot) = place(letter, gold).and_then(|i| slots.get_mut(i)) {
                *slot = line;
            }
        }
        if slots.iter().all(String::is_empty) {
            let why = Messages::standing_empty(used, !gold && money, w.locale);
            let line = format!("    [{why}]");
            match slots.first_mut() {
                Some(first) => *first = line,
                None => slots.push(line),
            }
        }
        let page = self.standing_page;
        Some(Standing { slots, side, page })
    }

    /// The window finds no room: C's two lines, and `perm_invent` goes off. `needs` names the
    /// sizes that would do and `yours` the size there is.
    // C: wintty.c ttyinv_create_window
    pub fn refuse_standing(&mut self, needs: &str, yours: &str) -> Vec<String> {
        self.set_option("!perm_invent");
        let locale = self.world().locale;
        let lines = vec![
            Messages::standing_refused(locale).to_string(),
            Messages::standing_needs(needs, yours, locale),
        ];
        self.remember_lines(&lines);
        lines
    }
}

/// The place of `letter`: `a` to `z` and `A` to `Z`, with gold `$` before them and `#` after.
// C: wintty.c selector_to_slot
fn place(letter: char, gold: bool) -> Option<usize> {
    let first = usize::from(gold);
    match letter {
        '$' => gold.then_some(0),
        'a'..='z' => Some(first + letter as usize - 'a' as usize),
        'A'..='Z' => Some(first + 26 + letter as usize - 'A' as usize),
        '#' => gold.then_some(53),
        _ => None,
    }
}

/// The name without its article, to show more of it.
// C: wintty.c ttyinv_add_menu
fn bare(name: &str) -> &str {
    ["a ", "an ", "the "]
        .iter()
        .find_map(|article| name.strip_prefix(article))
        .unwrap_or(name)
}
