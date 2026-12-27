//! M8b I2: the menu of what can be done with an object, and what its picks ask, against
//! the menus and the lines that C showed.

use nethacked_arena::ItemId;
use nethacked_core::{GoldUse, Reply};
use nethacked_data::ItemKindId as K;
use nethacked_sim::oracle::{self, TraceEvent};
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::Buc;

use crate::y1_form_tests::pack_hero;
use pack_hero::{act, carry_spe, hero, index, lines};

/// Hers, with `kind` in a stack of `quan`, and `kind` the engine's name for it known.
fn with(kind: K, quan: u32) -> (SimulationWorld, ItemId) {
    let mut w = hero();
    let id = carry_spe(&mut w, kind, Buc::Uncursed, 0);
    let item = &mut w.arena.items[id];
    item.quantity = quan;
    (item.obj.known, item.obj.bknown) = (true, true);
    w.set_oc_name_known(kind, true);
    (w, id)
}

/// The prompt and the rows of the menu of `id`.
fn menu(w: &mut SimulationWorld, id: ItemId) -> (String, Vec<String>) {
    w.step_player_action(ActionAst::ItemMenu(index(w, id)));
    let ask = w.pending_question().expect("the menu");
    let rows = ask.rows.into_iter().map(|r| r.text).collect();
    (ask.text, rows)
}

/// The lines of the picked row that has `word`, and the next question.
fn pick(w: &mut SimulationWorld, id: ItemId, word: &str) -> (Vec<String>, String) {
    let (_, rows) = menu(w, id);
    let row = rows.iter().position(|r| r.contains(word)).expect(word);
    answer(w, Reply::Picks(vec![(row, 0)]))
}

fn answer(w: &mut SimulationWorld, reply: Reply) -> (Vec<String>, String) {
    let said = act(w, ActionAst::Answer(reply));
    (
        said,
        w.pending_question().map_or_else(String::new, |q| q.text),
    )
}

/// C's menu after the last pick in `scene`: its prompt, and its rows but for the look into
/// the texts (L1).
fn c_menu(scene: &str) -> (String, Vec<String>) {
    let (mut rows, mut asked, mut picked) = (Vec::new(), String::new(), false);
    for event in oracle::load(scene).events {
        match event {
            TraceEvent::Cmd(c) if c.starts_with("pick ") => {
                (rows, picked) = (Vec::new(), true);
            }
            TraceEvent::Cmd(_) => picked = false,
            TraceEvent::Menu(row) if picked => rows.push(row),
            TraceEvent::Ask(text) if picked => asked = text,
            _ => {}
        }
    }
    rows.retain(|row: &String| !row.starts_with("Look up information"));
    (asked, rows)
}

// C: iactions.c itemactions
#[test]
fn each_object_has_the_rows_c_gives_it() {
    let mut cases = Vec::new();
    cases.push(("i2-do-quiver", with(K::DART, 5)));
    let (mut w, sword) = with(K::LONG_SWORD, 1);
    w.set_uwep(Some(sword));
    let dagger = carry_spe(&mut w, K::DAGGER, Buc::Uncursed, 0);
    w.set_uswapwep(Some(dagger));
    cases.push(("i2-do-swap", (w.clone(), sword)));
    cases.push(("i2-swap", (w, dagger)));
    let (mut w, darts) = with(K::DART, 5);
    w.set_uquiver(Some(darts));
    cases.push(("i2-worn", (w, darts)));
    cases.push(("i2-worn-things", with(K::RUBY, 1)));
    cases.push(("i2-do-dip", with(K::POT_WATER, 1)));
    for (scene, (mut w, id)) in cases {
        assert_eq!(menu(&mut w, id), c_menu(scene), "{scene}");
        let turn = w.scheduler.turn;
        assert_eq!(answer(&mut w, Reply::Quit), (vec![], String::new()));
        assert_eq!(w.scheduler.turn, turn);
    }
}

// C: invent.c adjust_split, doorganize_core
#[test]
fn a_stack_is_split_by_its_number_and_its_letter() {
    let (mut w, darts) = with(K::DART, 5);
    let (_, ask) = pick(&mut w, darts, "splitting");
    assert_eq!(ask, "Split off how many?");
    let (_, ask) = answer(&mut w, Reply::Text("2".into()));
    assert_eq!(ask, "Split 2 to what [a-zA-Z] (? see used letters)?");
    let (said, _) = answer(&mut w, Reply::Text("z".into()));
    assert_eq!(said, ["Splitting: z - 2 +0 darts."]);
    assert_eq!(w.arena.items[darts].quantity, 3);
}

// C: wield.c doquiver_core: the wielded stack goes in part or as a whole
#[test]
fn a_wielded_stack_that_is_readied_asks_for_all_but_one() {
    let (mut w, darts) = with(K::DART, 5);
    w.set_uwep(Some(darts));
    let (_, ask) = pick(&mut w, darts, "Quiver this stack");
    assert!(
        ask.starts_with("You are wielding 5 darts.  Ready 4 of them"),
        "{ask}"
    );
    answer(&mut w, Reply::Yes);
    assert_eq!(w.arena.items[darts].quantity, 1);
    assert_eq!(w.uwep(), Some(darts));
    assert_eq!(w.arena.items[w.uquiver().unwrap()].quantity, 4);
}

// C: potion.c dip_into
#[test]
fn a_potion_is_dipped_into() {
    let (mut w, water) = with(K::POT_WATER, 1);
    let dagger = carry_spe(&mut w, K::DAGGER, Buc::Uncursed, 0);
    let (_, ask) = pick(&mut w, water, "Dip something");
    assert!(
        ask.starts_with("What do you want to dip into the potion of water? ["),
        "{ask}"
    );
    let letter = w.inv_letter(dagger).to_string();
    answer(&mut w, Reply::Text(letter));
    assert!(!w.arena.items.contains_key(water), "the potion is used up");
}

// C: do.c dowipe, wipeoff: four turns of cream at a time
#[test]
fn wiping_takes_the_cream_off_her_face() {
    let mut w = hero();
    assert_eq!(
        act(&mut w, ActionAst::Wipe),
        ["Your face is already clean."]
    );
    w.plight.ucreamed = 10;
    w.make_blinded(10, false, &mut Vec::new());
    let said = act(&mut w, ActionAst::Wipe);
    assert_eq!(said, ["You've got the glop off.", "You can see again."]);
    assert_eq!(w.plight.ucreamed, 0);
}

// C: invent.c doprgold
#[test]
fn the_gold_in_her_bags_is_told_when_she_knows_of_it() {
    let mut w = hero();
    w.player_gold = 0;
    let told = |w: &SimulationWorld| {
        let mut events = Vec::new();
        w.clone().doprgold(&mut events);
        lines(&events)
    };
    assert_eq!(told(&w), ["Your wallet is empty."]);
    w.player_gold = 20;
    assert_eq!(told(&w), ["Your wallet contains 20 zorkmids."]);
    w.set_option("!verbose");
    assert_eq!(told(&w), ["You are carrying a total of 20 zorkmids."]);
    w.step_player_action(ActionAst::Gold(GoldUse::Menu));
    assert!(w.pending_question().is_some());
}

// C: cmd.c accept_menu_prefix
#[test]
fn m_is_refused_where_c_refuses_it() {
    let w = hero();
    let line = "The read command does not accept 'm' prefix.";
    assert_eq!(w.refuses_m("read").as_deref(), Some(line));
    assert_eq!(w.refuses_m("eat"), None);
}
