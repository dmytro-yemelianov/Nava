//! The see-worn commands: `)` `[` `=` `"` `(` `*` (C `invent.c doprwep`,
//! `doprarm`, `doprring`, `dopramulet`, `doprtool`, `doprinuse`). One
//! object is told as `prinv`'s line; several are `display_inventory`'s
//! in-use menu, as is one after `m`; a pick there opens the menu of what can
//! be done with it.

use nava_arena::ItemId;
use nava_core::ac::ArmorSlot;
use nava_data::WornMask;
use nava_i18n::{InUse, Messages};
use nava_sim::SimulationWorld;
use nava_types::ItemClass;

use super::{item_menu, nothing, Arm};
use crate::command::{Command, MenuMode, Plan, Prompt, PromptKind, Reply};
use crate::getobj::{carried_ids, Answers};
use crate::menus::{heading, line, Row};
use crate::naming::xprname;
use crate::session::AgentSession;

/// The slots C rates as in use, least to most (C `inuse_classify`), each
/// with its heading class: 1 is what no slot shows (a tied leash, a lit lamp), 2 armor, 3 weapons, 4 accessories. The rings are a right-handed
/// hero's: the off hand's first.
const RATINGS: [(WornMask, u8); 14] = [
    (WornMask::W_ARMU, 2),
    (WornMask::W_ARMF, 2),
    (WornMask::W_ARMG, 2),
    (WornMask::W_ARMH, 2),
    (WornMask::W_ARMS, 2),
    (WornMask::W_ARMC, 2),
    (WornMask::W_ARM, 2),
    (WornMask::W_QUIVER, 3),
    (WornMask::W_SWAPWEP, 3),
    (WornMask::W_WEP, 3),
    (WornMask::W_TOOL, 4),
    (WornMask::W_RINGL, 4),
    (WornMask::W_RINGR, 4),
    (WornMask::W_AMUL, 4),
];

impl AgentSession {
    /// The arm of a see-worn command.
    pub(super) fn see_worn(&self, cmd: Command, answers: &mut Answers) -> Arm {
        let w = self.world();
        let loc = w.locale;
        let slot = |m| w.worn().slot(m);
        let no_armor = w.no_armor_line();
        let (ids, label, none): (Vec<ItemId>, _, &str) = match cmd {
            Command::SeeWeapon if !self.menu_prefix || w.uwep().is_none() => {
                return Ok(Plan::Tell(doprwep(w)))
            }
            Command::SeeWeapon => {
                let held = [w.uwep(), w.uswapwep(), w.uquiver()];
                (held.into_iter().flatten().collect(), None, "")
            }
            // C: invent.c doprarm (uarm, uarmc, uarms, uarmh, uarmg, uarmf, uarmu)
            Command::SeeArmor => {
                use ArmorSlot::*;
                let order = [Suit, Cloak, Shield, Helmet, Gloves, Boots, Shirt];
                let ids = order.into_iter().filter_map(|s| w.worn_in(s)).collect();
                (ids, None, &no_armor)
            }
            // C: invent.c doprring (uright, then uleft)
            Command::SeeRings => {
                let ids: Vec<_> = [WornMask::W_RINGR, WornMask::W_RINGL]
                    .into_iter()
                    .filter_map(slot)
                    .collect();
                let label = if ids.len() == 1 {
                    InUse::Ring
                } else {
                    InUse::Rings
                };
                (ids, Some(label), Messages::not_wearing_any_rings(loc))
            }
            // C: invent.c dopramulet
            Command::SeeAmulet => {
                let ids = slot(WornMask::W_AMUL).into_iter().collect();
                (
                    ids,
                    Some(InUse::Amulet),
                    Messages::not_wearing_an_amulet(loc),
                )
            }
            // C: invent.c doprtool, tool_being_used
            Command::SeeTools => {
                let ids = carried_ids(w).into_iter().filter(|id| tool_in_use(w, *id));
                (ids.collect(), None, Messages::not_using_any_tools(loc))
            }
            _ => return doprinuse(w, cmd, answers),
        };
        match ids.as_slice() {
            [] => Ok(Plan::Tell(vec![none.into()])),
            // C display_pickinv: one object of interest is a message line
            [id] if !self.menu_prefix => Ok(Plan::Tell(vec![xprname(w, *id, true)])),
            _ => in_use_page(w, cmd, &ids, label, false, answers),
        }
    }
}

/// C `doprwep`: "You are %s." (`empty_handed`) with nothing wielded, else
/// `prinv(uwep)` and, while two-weaponing, `prinv(uswapwep)`.
// C: invent.c doprwep
fn doprwep(w: &SimulationWorld) -> Vec<String> {
    let Some(uwep) = w.uwep() else {
        return vec![Messages::unwielded(false, w.empty_handed(), w.locale)];
    };
    let mut lines = vec![xprname(w, uwep, true)];
    if let Some(swap) = w.uswapwep().filter(|_| w.worn().twoweap()) {
        lines.push(xprname(w, swap, true));
    }
    lines
}

/// C `tool_being_used`: the blindfold slot, a wielded or lit tool, or a tied leash.
fn tool_in_use(w: &SimulationWorld, id: ItemId) -> bool {
    let tool = w
        .arena
        .items
        .get(id)
        .is_some_and(|i| i.class == ItemClass::Tool);
    w.owornmask(id).intersects(WornMask::W_TOOL)
        || (tool && (w.uwep() == Some(id) || w.arena.items[id].obj.lamplit))
        || w.leash_in_use(id)
}

/// C `is_inuse`: worn, wielded, readied or a tool in use.
pub(crate) fn in_use(w: &SimulationWorld, id: ItemId) -> bool {
    let mask = WornMask(WornMask::W_ARMOR.0 | WornMask::W_ACCESSORY.0 | WornMask::W_WEAPONS.0);
    w.owornmask(id).intersects(mask) || tool_in_use(w, id)
}

/// C `inuse_classify`: the rating (bigger first) and heading class.
fn classify(w: &SimulationWorld, id: ItemId) -> (usize, u8) {
    let mask = match w.owornmask(id) {
        // the left hand is her main one
        WornMask::W_RINGL if w.lefty() => WornMask::W_RINGR,
        WornMask::W_RINGR if w.lefty() => WornMask::W_RINGL,
        mask => mask,
    };
    let found = RATINGS.iter().position(|(m, _)| mask.intersects(*m));
    match found {
        Some(i) => (i + 3, RATINGS[i].1),
        None => (if w.leash_in_use(id) { 1 } else { 2 }, 1),
    }
}

/// C `display_pickinv` in in-use order: "Inventory in use", then each
/// heading class's heading (`label` in place of "Accessories") and its
/// objects, the most important first; "bare hands (no weapon)" in the
/// weapon slot when `hands`.
// C: invent.c dispinv_with_action, display_pickinv
fn in_use_page(
    w: &SimulationWorld,
    cmd: Command,
    ids: &[ItemId],
    label: Option<InUse>,
    hands: bool,
    answers: &mut Answers,
) -> Arm {
    let rows = in_use_rows(w, ids, label, hands);
    if let Some(answer) = answers.take() {
        let picks = answer.picks().unwrap_or_default();
        let picked = picks.first().and_then(|(row, _)| rows.get(*row)?.0);
        return match picked {
            Some(id) => item_menu(w, id),
            None => nothing(),
        };
    }
    Err(Reply::Ask(Prompt {
        id: format!("display_inventory:{}", cmd_name(cmd)),
        text: String::new(),
        kind: PromptKind::Menu {
            items: rows.into_iter().map(|(_, item)| item).collect(),
            mode: MenuMode::One,
        },
    }))
}

/// The rows of [`in_use_page`].
// C: invent.c display_pickinv
fn in_use_rows(
    w: &SimulationWorld,
    ids: &[ItemId],
    label: Option<InUse>,
    hands: bool,
) -> Vec<Row<ItemId>> {
    let loc = w.locale;
    let puzzling = w.puzzling_pack();
    let mut listed: Vec<(usize, u8, Row<ItemId>)> = ids
        .iter()
        .map(|id| {
            let (rating, class) = classify(w, *id);
            let letter = crate::naming::letter(w, *id);
            let name = w.doname_with_cgender(*id, puzzling.as_ref());
            (rating, class, (Some(*id), line(name, letter)))
        })
        .collect();
    if hands {
        let gloves = w.worn_in(ArmorSlot::Gloves).is_some();
        let text = Messages::no_weapon_hands(gloves, &w.hands_word(), loc);
        listed.push((12, 3, (None, line(text, '-'))));
    }
    listed.sort_by(|a, b| b.0.cmp(&a.0));
    let head = |what| (None, heading(Messages::in_use_heading(what, loc)));
    let mut rows = vec![head(InUse::Top)];
    // C classes the objects as it compares them, all that she uses: of a lone one
    // it never learns the class, and gives it no heading
    let used = carried_ids(w).into_iter().filter(|id| in_use(w, *id));
    let lone = used.count() == 1 && w.uwep().is_some();
    let mut class = 0;
    for (_, c, row) in listed {
        if c != class && !lone {
            rows.push(head(match c {
                1 => InUse::Miscellaneous,
                2 => InUse::Armor,
                3 => InUse::Weapons,
                _ => label.unwrap_or(InUse::Accessories),
            }));
            class = c;
        }
        rows.push(row);
    }
    rows
}

// C: invent.c doprinuse
fn doprinuse(w: &SimulationWorld, cmd: Command, answers: &mut Answers) -> Arm {
    let ids: Vec<_> = carried_ids(w)
        .into_iter()
        .filter(|id| in_use(w, *id))
        .collect();
    if ids.is_empty() {
        let none = Messages::not_wearing_or_wielding(w.locale);
        return Ok(Plan::Tell(vec![none.into()]));
    }
    let hands = w.uwep().is_none();
    in_use_page(w, cmd, &ids, None, hands, answers)
}

/// C's command name of a see-worn command.
fn cmd_name(cmd: Command) -> &'static str {
    match cmd {
        Command::SeeWeapon => "seeweapon",
        Command::SeeArmor => "seearmor",
        Command::SeeRings => "seerings",
        Command::SeeAmulet => "seeamulet",
        Command::SeeTools => "seetools",
        _ => "seeall",
    }
}
