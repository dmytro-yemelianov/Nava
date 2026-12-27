//! Dropping several things, and the question about a corpse that petrifies (M8b P2).

use nethacked_arena::{CorpseSpecies, ItemId, ItemLocation};
use nethacked_core::Reply;
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, WornMask};
use nethacked_sim::question::QuestionKind;
use nethacked_sim::{ActionAst, GameEvent, SimulationWorld};
use nethacked_types::Buc;

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack.rs"]
mod pack;

use crate::p1_pay_tests::store;
use pack::{carry, hero};

fn act(w: &mut SimulationWorld, action: ActionAst) -> Vec<String> {
    let text = |e: GameEvent| match e {
        GameEvent::LogMessage { text } => Some(text),
        _ => None,
    };
    let events = w.step_player_action(action);
    events.into_iter().filter_map(text).collect()
}

fn answer(w: &mut SimulationWorld, reply: Reply) -> Vec<String> {
    act(w, ActionAst::Answer(reply))
}

/// Picks the rows that start with `rows`, each with its count.
fn pick(w: &mut SimulationWorld, rows: &[(&str, u32)]) -> Vec<String> {
    let menu = w.pending_question().expect("a menu").rows;
    let row = |text: &str| menu.iter().position(|r| r.text.starts_with(text)).unwrap();
    let picks = rows.iter().map(|(text, n)| (row(text), *n)).collect();
    answer(w, Reply::Picks(picks))
}

fn asked(w: &SimulationWorld) -> String {
    w.pending_question().map_or(String::new(), |q| q.text)
}

fn on_floor(w: &SimulationWorld, item: ItemId) -> bool {
    matches!(w.arena.items[item].location, ItemLocation::Floor(_))
}

fn index(w: &SimulationWorld, item: ItemId) -> usize {
    w.invent().iter().position(|&i| i == item).unwrap()
}

/// She carries two kinds of things.
fn two_kinds() -> (SimulationWorld, ItemId, ItemId) {
    let mut w = hero();
    let apple = carry(&mut w, K::APPLE, 1);
    let dagger = carry(&mut w, K::DAGGER, 1);
    (w, apple, dagger)
}

fn cockatrice(w: &mut SimulationWorld, quan: u32) -> ItemId {
    let corpse = carry(w, K::CORPSE, quan);
    w.arena.items[corpse].corpse_species =
        Some(CorpseSpecies::Vanilla(M::COCKATRICE.c_name().into()));
    corpse
}

// C: pickup.c query_category; do.c menu_drop
#[test]
fn auto_select_all_is_asked_about_and_no_leaves_the_kinds() {
    const ASKS: &str = "Really autoselect All?";
    let (mut w, apple, dagger) = two_kinds();
    w.step_player_action(ActionAst::DropTypes);
    assert_eq!(asked(&w), "Drop what type of items?");
    let said = pick(&mut w, &[("Auto-select", 0)]);
    assert_eq!(said, ["No relevant items selected."]);
    assert!(w.pending.is_none());

    assert!(w.set_option("paranoid_confirmation:Autoall").accepted);
    let kinds = [("Auto-select", 0), ("Comestibles", 0)];
    for (rows, reply, left) in [
        // with a kind, no takes the `A` away
        (&kinds[..], Reply::No, Some(1)),
        // alone it becomes all kinds
        (&kinds[..1], Reply::No, Some(2)),
        (&kinds[..], Reply::Quit, None),
    ] {
        w.step_player_action(ActionAst::DropTypes);
        pick(&mut w, rows);
        assert_eq!(asked(&w), ASKS);
        answer(&mut w, reply);
        let menu = w.pending_question().map(|q| q.rows.len());
        assert_eq!(menu, left);
        if menu.is_some() {
            assert_eq!(asked(&w), "What would you like to drop?");
            answer(&mut w, Reply::Quit);
        }
        assert!(w.pending.is_none() && !on_floor(&w, apple));
    }
    w.step_player_action(ActionAst::DropTypes);
    pick(&mut w, &kinds);
    answer(&mut w, Reply::Yes);
    assert!(on_floor(&w, apple) && !on_floor(&w, dagger));
}

// C: do.c better_not_try_to_drop_that, drop
#[test]
fn a_petrifying_corpse_is_dropped_for_the_whole_word_only() {
    const ASKS: &str = "Drop the cockatrice corpse without hand protection on?";
    for (word, dropped) in [("y", false), ("no", false), ("yes", true)] {
        // `d`, `d` with a count, and `D`
        for how in 0..3 {
            let mut w = hero();
            let corpse = cockatrice(&mut w, 2);
            let apple = carry(&mut w, K::APPLE, 1);
            let turn = w.scheduler.turn;
            let i = index(&w, corpse);
            w.step_player_action(match how {
                0 => ActionAst::Drop(i),
                1 => ActionAst::DropCount { item: i, count: 1 },
                _ => ActionAst::DropSome {
                    picks: vec![(i, 0), (index(&w, apple), 0)],
                },
            });
            let q = w.pending_question().expect("the question");
            assert!(q.text.starts_with(ASKS), "{}", q.text);
            assert_eq!((q.kind, w.scheduler.turn), (QuestionKind::Text, turn));
            answer(&mut w, Reply::Text(word.into()));
            assert!(w.pending.is_none());
            let floor = w
                .arena
                .items
                .values()
                .filter(|o| o.is_corpse() && matches!(o.location, ItemLocation::Floor(_)));
            let floor: u32 = floor.map(|o| o.quantity).sum();
            let all = [2, 1, 2][how];
            assert_eq!(floor, if dropped { all } else { 0 }, "{word} {how}");
            assert_eq!(on_floor(&w, apple), how == 2);
            assert_eq!(w.scheduler.turn > turn, dropped || how == 2, "{word} {how}");
        }
    }
}

// C: do.c menudrop_split, canletgo
#[test]
fn what_cannot_be_split_is_refused_whole() {
    let mut w = hero();
    let stones = carry(&mut w, K::LOADSTONE, 3);
    w.arena.items[stones].buc = Buc::Cursed;
    let refused = |any| format!("For some reason, you cannot drop{any} the stones!");
    for (count, any) in [(0, ""), (1, " any of"), (3, "")] {
        let picks = vec![(index(&w, stones), count)];
        let said = act(&mut w, ActionAst::DropSome { picks });
        assert_eq!(said, [refused(any)], "{count}");
    }
    let one = ActionAst::DropCount {
        item: index(&w, stones),
        count: 1,
    };
    assert_eq!(act(&mut w, one), [refused(" any of")]);
    assert_eq!(w.arena.items[stones].quantity, 3);

    let mut w = hero();
    let daggers = carry(&mut w, K::DAGGER, 3);
    w.arena.items[daggers].buc = Buc::Cursed;
    w.setworn(Some(daggers), WornMask::W_WEP);
    let picks = vec![(index(&w, daggers), 1)];
    let said = act(&mut w, ActionAst::DropSome { picks });
    assert_eq!(said, ["You cannot drop something welded to your hand."]);
    assert_eq!(w.arena.items[daggers].quantity, 3);
}

// C: do.c doddrop
#[test]
fn a_menu_that_drops_nothing_keeps_what_she_had_begun() {
    for (reply, kept) in [(Reply::Quit, true), (Reply::Picks(vec![(0, 0)]), false)] {
        let mut w = hero();
        let apple = carry(&mut w, K::APPLE, 1);
        w.marks.trapinfo.tobj = Some(apple); // a trap half set
        w.step_player_action(ActionAst::DropTypes);
        // one kind of one state: its things at once
        assert_eq!(asked(&w), "What would you like to drop?");
        answer(&mut w, reply);
        assert_eq!(on_floor(&w, apple), !kept);
        assert_eq!(w.marks.trapinfo.tobj.is_some(), kept);
    }
}

// C: do.c menu_drop; shk.c sellobj
#[test]
fn gold_is_a_row_of_the_menu_and_goes_to_the_shopkeeper() {
    let (mut w, _) = store(100);
    let axe = carry(&mut w, K::PICK_AXE, 1);
    let gold = w.player_gold;
    w.step_player_action(ActionAst::DropTypes);
    pick(&mut w, &[("All types", 0)]);
    let q = w.pending_question().unwrap();
    assert_eq!(q.rows[0].letter, '$');
    pick(&mut w, &[(&q.rows[0].text, 40)]);
    assert_eq!(w.player_gold, gold - 40);
    assert!(w.pending.is_none() && !on_floor(&w, axe));
}
