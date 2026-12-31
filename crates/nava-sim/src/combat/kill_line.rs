//! The line of a monster's death by the hero's hand.

use nava_data::{mondata, ruleset::MonsterDef};
use nava_i18n::monnam::{victim_nam, MonsterView};
use nava_i18n::Messages;
use nava_types::Locale;

/// C `xkilled`'s line for the hero who killed the monster of `view`, of the
/// species `def`: "You kill the jackal!", "You destroy the zombie!".
// C: part of xkilled (mon.c)
pub(crate) fn you_kill(view: &MonsterView, def: Option<&MonsterDef>, locale: Locale) -> String {
    let destroy = def.is_some_and(mondata::nonliving);
    Messages::you_kill(destroy, &victim_nam(view, locale), locale)
}
