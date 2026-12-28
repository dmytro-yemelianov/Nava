//! The keys of a menu, from `?` (options.c `show_menu_controls`).

use nethacked_i18n::words::Words;

use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// The page of the keys that a menu window takes.
    // decided: C pans a menu with `}` and `{` where its window can (`wc2 menu_shift`): for
    // `perm_invent`, which the frontends do not draw
    // C: pager.c domenucontrols; options.c show_menu_controls (its `?k` layout)
    pub(crate) fn domenucontrols(&self, events: &mut Vec<GameEvent>) {
        let say = |en: &str| Words::HelpHeading.say(en, self.locale).to_string();
        let both =
            |what: &str, all: char, page: char| format!("{:>8}     {:<6} {page}", say(what), all);
        let go = |what: &str, key: char, where_to: &str| {
            format!("{what:>8}     {key:<6} {}", say(where_to))
        };
        let mut lines = vec![
            say("Menu control keys:"),
            String::new(),
            format!("{:>9}  {:<6} {}", "", say("Whole"), say("Current")),
            format!(
                "{:>9}  {:<6} {}",
                "",
                format!(" {}", say("Menu")),
                format!(" {}", say("Page"))
            ),
            both("Select", '.', ','),
            both("Invert", '@', '~'),
            both("Deselect", '-', '\\'),
            String::new(),
            go(&say("Go to"), '>', "Next page"),
            go("", '<', "Previous page"),
            go("", '^', "First page"),
            go("", '|', "Last page"),
            String::new(),
            // the typo is C's
            go(
                &say("Search"),
                ':',
                "Exter a target string and invert all matching entries",
            ),
            String::new(),
        ];
        let others = [
            ("Return", "Accept current choice(s) and dismiss menu"),
            ("Enter", "Same as Return"),
            ("Space", "If not on last page, advance one page;"),
            ("     ", "when on last page, treat like Return"),
            ("Escape", "Cancel menu without making any choice(s)"),
        ];
        let mut other = say("Other ");
        lines.extend(others.map(|(key, does)| {
            let line = format!("{other:>9}  {key:<8} {}", say(does));
            other.clear();
            line
        }));
        let title = String::new();
        events.push(GameEvent::Page { title, lines });
    }
}
