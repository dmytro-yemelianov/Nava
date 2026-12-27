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
// not modelled: "Really autoselect All?" of `paranoid_confirmation:Autoall`, and the line
// "No relevant items selected." of `A` alone, in the menus of a container (M8)
// C: pickup.c query_category
pub(crate) fn query_category(
    w: &mut SimulationWorld,
    objs: &[MenuObj],
    flags: CategoryFlags,
    ask: MenuAsk,
    answers: &mut Answers,
) -> Result<Vec<Pick>, Reply> {
    let lines = match w.category_menu(objs, flags) {
        CategoryMenu::Only(only) => return Ok(only.into_iter().collect()),
        CategoryMenu::Lines(lines) => lines,
    };
    let rows = lines.into_iter().map(row).collect();
    let picked = ask.select(rows, answers)?.unwrap_or_default();
    let picked: Vec<Pick> = picked.into_iter().map(|(pick, _)| pick).collect();
    // `A` is ignored unless some other choices are also picked
    Ok(match picked.as_slice() {
        [Pick::Auto] => Vec::new(),
        _ => picked,
    })
}
