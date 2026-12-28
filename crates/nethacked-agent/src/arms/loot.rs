//! The menus about a container (C pickup.c `in_or_out_menu`, `menu_loot`): the
//! engine asks what to do and offers the objects; here the hero names kinds of
//! them first, as in C.

use nethacked_core::Reply as Told;
use nethacked_i18n::{LootWhat, Messages};
use nethacked_sim::options::PARANOID_CONFIRM;
use nethacked_sim::question::{LootQuestion, LootStage, LootStep};
use nethacked_sim::{ActionAst, SimulationWorld};

use crate::command::{MenuMode, Plan, Reply};
use crate::getobj::{ask_item_as, carried_ids, Answers, Fit, ItemPick, ItemQuery};
use crate::menus::{self, CategoryFlags, Filter, MenuAsk, Obj, Objlist, ObjlistFlags, Pick};
use crate::question::menu_rows;
use crate::session::AgentSession;

use super::agree::paranoid_ynq;

/// `getobj("stash", stash_ok, GETOBJ_PROMPT | GETOBJ_ALLOWCNT)`.
const STASH: ItemQuery = ItemQuery {
    verb: "stash",
    fit: stash_ok,
    gold: Fit::Suggest,
    prompt_always: true,
    hands: Fit::Exclude,
    allow_count: true,
};

/// The container does not go into itself.
// C: pickup.c stash_ok
fn stash_ok(w: &SimulationWorld, index: usize) -> Fit {
    match (w.looted(), carried_ids(w).get(index)) {
        (Some(container), Some(&id)) if container == id => Fit::Inaccess,
        (_, Some(_)) => Fit::Suggest,
        _ => Fit::Exclude,
    }
}

impl AgentSession {
    /// The answer to a question about a container.
    // C: pickup.c doloot_core, in_or_out_menu, menu_loot
    #[allow(clippy::result_large_err)]
    pub(crate) fn answer_loot(
        &mut self,
        q: &LootQuestion,
        answers: &mut Answers,
    ) -> Result<Plan, Reply> {
        let told = match &q.stage {
            LootStage::Which(_) => self.loot_menu("loot", MenuMode::Any, answers)?,
            LootStage::Do(_) => self.loot_menu("in_or_out", MenuMode::One, answers)?,
            LootStage::Step(run) if run.steps.first() == Some(&LootStep::Stash) => {
                self.stash_one(q, answers)?
            }
            LootStage::Step(run) => {
                let put_in = run.steps.first() == Some(&LootStep::In);
                menu_loot(self.world_mut(), q, put_in, answers)?
            }
        };
        Ok(Plan::Act(ActionAst::Answer(told)))
    }

    /// A menu whose rows are the engine's.
    #[allow(clippy::result_large_err)]
    pub(super) fn loot_menu(
        &self,
        id: &str,
        how: MenuMode,
        answers: &mut Answers,
    ) -> Result<Told, Reply> {
        let Some(q) = self.pending_question() else {
            return Ok(Told::Quit);
        };
        let ask = MenuAsk {
            id,
            title: q.text.clone(),
            how,
        };
        let picks = ask.select(menu_rows(self.world(), &q), answers)?;
        Ok(picks.map_or(Told::Quit, Told::Picks))
    }

    /// `s`: one thing, by its letter. An answer that is none puts nothing in.
    // C: pickup.c use_container
    #[allow(clippy::result_large_err)]
    fn stash_one(&mut self, q: &LootQuestion, answers: &mut Answers) -> Result<Told, Reply> {
        let container = self.world().looted();
        let title = container.map(|c| self.world_mut().loot_what(c, LootWhat::Stash));
        let (item, count) = match ask_item_as(self, "stash", title, &STASH, answers) {
            Ok(ItemPick::Index(i)) => (Some(i), 0),
            Ok(ItemPick::Count(i, n)) => (Some(i), n),
            Ok(ItemPick::Purse(n)) => (None, n.unwrap_or(0)),
            Err(ask @ Reply::Ask(_)) => return Err(ask),
            Ok(ItemPick::Hands) | Err(_) => return Ok(Told::Quit),
        };
        let w = self.world();
        let obj = item.map_or(Some(Obj::Purse), |i| {
            carried_ids(w).get(i).copied().map(Obj::Item)
        });
        let row = objs(w, q).iter().position(|o| Some(*o) == obj);
        Ok(row.map_or(Told::Quit, |row| Told::Picks(vec![(row, count)])))
    }
}

/// What the rows of a step stand for.
fn objs(w: &SimulationWorld, q: &LootQuestion) -> Vec<Obj> {
    let obj = |item| match w.arena.items.contains_key(item) {
        true => Obj::Item(item),
        false => Obj::Purse,
    };
    q.rows.iter().map(|row| obj(row.item)).collect()
}

/// What `menu_loot` asks, of kinds or of objects.
// C: pickup.c menu_loot
fn loot_title(w: &mut SimulationWorld, put_in: bool, kinds: bool) -> String {
    let what = match (put_in, kinds) {
        (false, true) => LootWhat::KindsOut,
        (true, true) => LootWhat::KindsIn,
        (false, false) => LootWhat::Out,
        (true, false) => LootWhat::In,
    };
    let container = w.looted();
    container.map_or(String::new(), |c| w.loot_what(c, what))
}

/// The kinds, then the objects of those kinds; with `A`, all of them at once.
// C: pickup.c menu_loot
#[allow(clippy::result_large_err)]
fn menu_loot(
    w: &mut SimulationWorld,
    q: &LootQuestion,
    put_in: bool,
    answers: &mut Answers,
) -> Result<Told, Reply> {
    let all = objs(w, q);
    let flags = CategoryFlags {
        all_types: true,
        justpicked: true,
        choose_all: true,
        hint: true,
        ..CategoryFlags::default()
    };
    let ask = MenuAsk {
        id: "loot_category",
        title: loot_title(w, put_in, true),
        how: MenuMode::Any,
    };
    let mut kinds = menus::query_counted(w, &all, flags, ask, answers)?;
    let with_auto = matches!(kinds[..], [(Pick::Auto, _), ..]);
    if with_auto && !auto_confirmed(w, &mut kinds, answers)? {
        return Ok(Told::Auto(Vec::new())); // `A` alone
    }
    let count = count_of_p(&kinds);
    let kinds: Vec<Pick> = kinds.into_iter().map(|(kind, _)| kind).collect();
    if kinds.is_empty() {
        return Ok(Told::Quit);
    }
    let everything = kinds.contains(&Pick::All) || kinds == [Pick::Auto];
    let filter = Filter::of(&kinds);
    let allow = |w: &SimulationWorld, obj: Obj| everything || filter.allows(w, obj);
    let row = |obj: Obj| all.iter().position(|o| *o == obj);
    if kinds.contains(&Pick::Auto) {
        let rows = all.iter().enumerate().filter(|(_, o)| allow(w, **o));
        return Ok(Told::Auto(rows.map(|(i, _)| i).collect()));
    }
    if put_in && kinds.contains(&Pick::JustPicked) {
        let mut just = all.iter().enumerate().filter(|(_, o)| o.justpicked(w));
        if let (Some((only, _)), None) = (just.next(), just.next()) {
            return Ok(Told::Picks(vec![(only, count)]));
        }
    }
    let flags = ObjlistFlags {
        use_invlet: put_in && w.options.fixinv,
        venom: true,
        ..ObjlistFlags::default()
    };
    let ask = MenuAsk {
        id: "loot_objlist",
        title: loot_title(w, put_in, false),
        how: MenuMode::Any,
    };
    let picked = match menus::query_objlist(w, &all, flags, ask, &allow, answers)? {
        Objlist::Picked(picked) => picked,
        Objlist::Nothing | Objlist::Cockatrice => Vec::new(),
    };
    let rows = picked.into_iter().filter_map(|(o, n)| Some((row(o)?, n)));
    Ok(Told::Picks(rows.collect()))
}

/// The count typed before `P`, 0 for none.
// C: part of pickup.c menu_loot
fn count_of_p(kinds: &[(Pick, u32)]) -> u32 {
    let picked = kinds.iter().find(|(kind, _)| *kind == Pick::JustPicked);
    picked.map_or(0, |(_, count)| *count)
}

/// `A` is asked about once more with `paranoid_confirmation:Autoall`: no takes it away, and
/// leaves all kinds to pick from if it was alone. False: it was alone without that option.
// C: pickup.c query_category (its end)
#[allow(clippy::result_large_err)]
fn auto_confirmed(
    w: &SimulationWorld,
    kinds: &mut Vec<(Pick, u32)>,
    answers: &mut Answers,
) -> Result<bool, Reply> {
    if !w.paranoid_auto_all() {
        return Ok(kinds.len() > 1);
    }
    let query = Messages::really_auto_select_all(w.locale);
    let words = (w.paranoid(PARANOID_CONFIRM), true);
    match paranoid_ynq(w, "query_category", query, words, answers)? {
        nethacked_core::Reply::Yes => {}
        nethacked_core::Reply::No if kinds.len() > 1 => drop(kinds.remove(0)),
        nethacked_core::Reply::No => *kinds = vec![(Pick::All, 0)],
        _ => kinds.clear(),
    }
    Ok(true)
}
