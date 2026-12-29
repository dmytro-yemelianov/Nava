//! The lines of the pages (C's windows), compared line by line as the
//! messages are: a `Page` event is its title, if it has one, and its lines.

use nethacked_sim::world::SimulationWorld;
use std::borrow::Cow;

use nethacked_i18n::{Locale, Messages};
use nethacked_types::DoorState;

use nethacked_sim::events::GameEvent;

/// C's line of the time played, which the kit's clock does not tell alike.
// C: insight.c basics_enlightenment
const ELAPSED: &str = "Total elapsed playing time ";

/// The echo of a count while it is typed, which the frontend shows.
// C: cmd.c get_count
const TYPED_COUNT: &str = "Count: ";

/// How the title of the page of enlightenment ends: no other menu's does.
// C: insight.c enlightenment
pub(super) const ATTRIBUTES: &str = "'s attributes:";

/// How the title of the menu of a monster's belongings ends.
// C: invent.c display_minventory
const POSSESSIONS: &str = " possessions:";

/// Whether the lines of a `win` (not a `menu`) window of this command are a
/// page's: the other windows are the frontend's. C's overview is a menu.
fn shows_a_page(group: &[String], menu: bool) -> bool {
    let commands = [
        "ext chat", // the Oracle's major consultation
        "ext chronicle",
        "ext conduct",
        "ext genocided",
        "ext vanquished",
        "key \\",
        "key `",
        "key /",
        "key &",
        "pickrow Look up", // of the item's menu
        "key ^V",          // the text of the quest's level
        "key ^W",          // the lines of a quest artifact she wishes for
    ];
    if menu {
        return group.iter().any(|g| g == "ext overview"); // the engine shows it as a page
    }
    group.iter().any(|g| commands.contains(&g.as_str()))
}

/// Whether a window's line of this command is compared. The overview is a menu of C's, of levels
/// that only the start of an end scene tells.
pub(super) fn is_shown(
    group: &[String],
    menu: bool,
    ends: bool,
    world: Option<&SimulationWorld>,
) -> bool {
    let knows = |w: &SimulationWorld| w.find_mapseen(w.u_uz()).is_some();
    let levels = !menu || ends || world.is_some_and(knows);
    levels && shows_a_page(group, menu) || ends && shows_a_page(group, true)
}

/// Whether it is the first line of the window of `help_dir`.
// C: cmd.c help_dir
pub(super) fn helps_to_a_direction(line: &str) -> bool {
    line.starts_with("cmdassist: Invalid direction") || line.starts_with("Valid direction keys")
}

/// Whether a window after the draw at `site` is a novel's passage.
// C: files.c read_tribute, choose_passage
pub(super) fn shows_a_passage(site: &str) -> bool {
    site.contains("choose_passage")
}

/// Whether the line is compared.
pub(crate) fn compared(line: &str) -> bool {
    !line.trim_start().starts_with(ELAPSED) && !line.starts_with(TYPED_COUNT)
}

/// Whether the line is C's `impossible` for the level that the kit's `mklv` makes with the
/// hero off the map, which no game says.
// C: scripts/oracle/orclevel.h oracle_mklv; display.c newsym
pub(super) fn of_the_kit(line: &str) -> bool {
    [
        "newsym: attempting screen update for <0,0>",
        "Program in disorder!  (Saving and reloading may fix this problem.)",
        "Please report these messages to devteam@nethack.org.",
    ]
    .contains(&line)
}

/// The lines of the screen an event is: the frontends word a door's own event.
pub(super) fn lines_of(event: &GameEvent, locale: Locale) -> Vec<Cow<'_, str>> {
    match event {
        // as the driver writes them
        GameEvent::ShowFile { name } => vec![format!("file {name}").into()],
        GameEvent::MsgHistory { text } => vec![format!("history {text}").into()],
        other => borrowed_lines(other, locale)
            .into_iter()
            .map(Cow::Borrowed)
            .collect(),
    }
}

fn borrowed_lines(event: &GameEvent, locale: Locale) -> Vec<&str> {
    match event {
        GameEvent::LogMessage { text } => vec![text],
        // a menu of C, which is not compared
        GameEvent::Page { title, .. } if title.ends_with(POSSESSIONS) => Vec::new(),
        GameEvent::Page { title, lines } => {
            let title = Some(title).filter(|t| !t.is_empty());
            title.into_iter().chain(lines).map(String::as_str).collect()
        }
        GameEvent::DoorToggled {
            told: Some(line), ..
        } => vec![line.as_str()],
        GameEvent::DoorToggled { new_state, .. } => match new_state {
            DoorState::Open => vec![Messages::door_opens(locale)],
            DoorState::Closed => vec![Messages::door_closes(locale)],
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}
