//! The menu of objects (C `pickup.c query_objlist`).

// Every error is an Ask or a Refused reply, never the large Done.
#![allow(clippy::result_large_err)]

use nethacked_arena::ItemLocation;
use nethacked_sim::SimulationWorld;

use super::{row, MenuAsk, Obj, ObjlistFlags};
use crate::command::Reply;
use crate::getobj::Answers;

/// What came of an object menu.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Objlist {
    /// Nothing may be picked, and nothing was asked.
    Nothing,
    /// The picks and how many of each. Empty: the menu was closed.
    Picked(Vec<(Obj, u32)>),
    /// A blind hero would feel a cockatrice corpse: C drops the menu and
    /// looks at what is here.
    Cockatrice,
}

/// Asks which of the objects `objs` that `allow` lets through the hero means.
/// They stand under the headings of their classes, by letter or as `sortloot`
/// has them; one worn by the engulfer the hero is inside is not picked
/// alone.
// C: pickup.c query_objlist
pub(crate) fn query_objlist(
    w: &mut SimulationWorld,
    objs: &[Obj],
    flags: ObjlistFlags,
    ask: MenuAsk,
    allow: &dyn Fn(&SimulationWorld, Obj) -> bool,
    answers: &mut Answers,
) -> Result<Objlist, Reply> {
    let allowed: Vec<Obj> = objs.iter().copied().filter(|obj| allow(w, *obj)).collect();
    let worn_inside = objs.first().and_then(|o| o.item()).is_some_and(|id| {
        let item = &w.arena.items[id];
        let carrier = match item.location {
            ItemLocation::CarriedBy(mon) => Some(mon),
            _ => None,
        };
        carrier.is_some_and(|mon| w.engulfing_u(mon)) && item.obj.owornmask != 0
    });
    match allowed.as_slice() {
        [] => return Ok(Objlist::Nothing),
        [one] if flags.autoselect_single && !worn_inside => {
            return Ok(Objlist::Picked(vec![(*one, one.quan(w))]));
        }
        _ => {}
    }
    // also a corpse that `allow` does not let through
    let mut items = objs.iter().filter_map(|obj| obj.item());
    if flags.feel_cockatrice && items.any(|id| w.will_feel_cockatrice(id, false)) {
        return Ok(Objlist::Cockatrice);
    }
    let rows = w
        .objlist_lines(&allowed, flags)
        .into_iter()
        .map(row)
        .collect();
    let picked = ask.select(rows, answers)?.unwrap_or_default();
    let counted = |(obj, count): (Obj, u32)| match obj.quan(w) {
        quan if count == 0 || count > quan => (obj, quan),
        _ => (obj, count),
    };
    Ok(Objlist::Picked(picked.into_iter().map(counted).collect()))
}
