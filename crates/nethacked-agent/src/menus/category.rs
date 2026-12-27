//! The menu of kinds of objects (C `pickup.c query_category`).

// Every error is an Ask or a Refused reply, never the large Done.
#![allow(clippy::result_large_err)]

use nethacked_sim::menus::{CategoryMenu, MenuObj};
use nethacked_sim::SimulationWorld;

use super::{row, CategoryFlags, MenuAsk, Pick};
use crate::command::Reply;
use crate::getobj::Answers;

/// Asks which kinds of the objects `objs` the hero means. One class with one state is picked
/// without asking. Empty: nothing picked.
// C: pickup.c query_category
pub(crate) fn query_category(
    w: &mut SimulationWorld,
    objs: &[MenuObj],
    flags: CategoryFlags,
    ask: MenuAsk,
    answers: &mut Answers,
) -> Result<Vec<Pick>, Reply> {
    let picked = query_counted(w, objs, flags, ask, answers)?;
    Ok(picked.into_iter().map(|(pick, _)| pick).collect())
}

/// [`query_category`] with the count typed before each kind.
// C: pickup.c query_category
pub(crate) fn query_counted(
    w: &mut SimulationWorld,
    objs: &[MenuObj],
    flags: CategoryFlags,
    ask: MenuAsk,
    answers: &mut Answers,
) -> Result<Vec<(Pick, u32)>, Reply> {
    let lines = match w.category_menu(objs, flags) {
        CategoryMenu::Only(only) => return Ok(only.into_iter().map(|pick| (pick, 0)).collect()),
        CategoryMenu::Lines(lines) => lines,
    };
    let rows = lines.into_iter().map(row).collect();
    Ok(ask.select(rows, answers)?.unwrap_or_default())
}
