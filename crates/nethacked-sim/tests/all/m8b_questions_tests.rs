//! The questions, the command queue and the loops that stop for an answer (M8b X2).

use nethacked_arena::{ItemId, ItemLocation};
use nethacked_core::Reply;
use nethacked_data::ItemKindId as K;
use nethacked_sim::cmdq::{Canned, Cq, Queued};
use nethacked_sim::question::{PendingQuestion, QuestionKind};
use nethacked_sim::{ActionAst, AfterPickup, SimulationWorld, Tile};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack.rs"]
mod pack;

use crate::p1_pay_tests::store;
use pack::{carry, floor};

fn answer(w: &mut SimulationWorld, reply: Reply) {
    w.step_player_action(ActionAst::Answer(reply));
}

fn index(w: &SimulationWorld, item: ItemId) -> usize {
    w.invent().iter().position(|&i| i == item).unwrap()
}

fn on_floor(w: &SimulationWorld, item: ItemId) -> bool {
    matches!(w.arena.items[item].location, ItemLocation::Floor(_))
}

fn row_of(w: &SimulationWorld, prefix: &str) -> usize {
    let rows = w.pending_question().expect("a menu").rows;
    rows.iter()
        .position(|r| r.text.starts_with(prefix))
        .unwrap()
}

// C: cmd.c paranoid_ynq; apply.c do_break_wand
#[test]
fn a_paranoid_question_wants_the_whole_word() {
    for (bits, words, broken) in [
        ("+wand-break", &["y"][..], false),
        ("+wand-break", &["yes"][..], true),
        // under Confirm it asks again until it hears yes or no
        ("+wand-break confirm", &["y", "yes"][..], true),
        ("+wand-break confirm", &["y", "no"][..], false),
    ] {
        let mut w = one_hero::new(1);
        let set = w.set_option(&format!("paranoid_confirmation:{bits}"));
        assert!(set.accepted, "{bits}: {:?}", set.messages);
        let wand = carry(&mut w, K::WAN_LIGHT, 1);
        let i = index(&w, wand);
        w.step_player_action(ActionAst::BreakWand(i));
        let asked = w.pending_question().unwrap();
        assert_eq!(asked.kind, QuestionKind::Text);
        for (nth, word) in words.iter().enumerate() {
            if nth > 0 {
                let again = w.pending_question().expect("asked again").text;
                assert!(again.starts_with("\"Yes\" or \"No\": "), "{again}");
            }
            answer(&mut w, Reply::Text(word.to_string()));
        }
        assert!(w.pending.is_none());
        assert_eq!(!w.invent().contains(&wand), broken, "{bits} {words:?}");
    }
}

// C: options.c doset_simple
#[test]
fn the_menu_of_options_changes_a_boolean_and_asks_for_a_compound() {
    let mut w = one_hero::new(1);
    let before = w.option_value("autopickup").unwrap();
    w.step_player_action(ActionAst::Options);
    let row = row_of(&w, "autopickup ");
    answer(&mut w, Reply::Picks(vec![(row, 0)]));
    assert_ne!(w.option_value("autopickup").unwrap(), before);

    // the menu is back; its compound asks and comes back too
    let row = row_of(&w, "fruit ");
    answer(&mut w, Reply::Picks(vec![(row, 0)]));
    assert_eq!(w.pending_question().unwrap().text, "Set fruit to what?");
    answer(&mut w, Reply::Text("mango".into()));
    assert_eq!(w.option_value("fruit").as_deref(), Some("mango"));
    answer(&mut w, Reply::Quit);
    assert!(w.pending.is_none());
}

// C: options.c doset_simple_menu, handler_pickup_burden, handler_paranoid_confirmation
#[test]
fn the_advanced_options_open_their_menus_of_values_and_go_back() {
    let mut w = one_hero::new(1);
    w.ask_options(&[("time".into(), false)], false);
    let row = row_of(&w, "time ");
    answer(&mut w, Reply::Picks(vec![(row, 0)]));
    assert_eq!(w.drawn_options(), Some(vec![("time".into(), true)]));

    let row = row_of(&w, "Advanced...");
    answer(&mut w, Reply::Picks(vec![(row, 0)]));
    let row = row_of(&w, "pickup_burden ");
    answer(&mut w, Reply::Picks(vec![(row, 0)]));
    let row = row_of(&w, "[ ] strained");
    answer(&mut w, Reply::Picks(vec![(row, 0)]));
    assert_eq!(w.option_value("pickup_burden").as_deref(), Some("strained"));

    let row = row_of(&w, "paranoid_confirmation ");
    answer(&mut w, Reply::Picks(vec![(row, 0)]));
    let row = row_of(&w, "[ ] quit");
    answer(&mut w, Reply::Picks(vec![(row, 0)]));
    row_of(&w, "[X] quit"); // ticked, and the menu stays
    answer(&mut w, Reply::Quit);
    answer(&mut w, Reply::Quit);
    row_of(&w, "Advanced...");
    answer(&mut w, Reply::Quit);
    assert!(w.pending.is_none());
}

// C: options.c optfn_boolean, config_erradd
#[test]
fn the_setter_speaks_the_games_language_and_keeps_what_differs() {
    let mut w = one_hero::new(1);
    w.locale = nethacked_types::Locale::Uk;
    let said = w.set_option("zzz").messages;
    assert_eq!(said, ["Невідома опція 'zzz'."]);
    assert!(w.set_option("pickup_burden:n").accepted);
    assert!(w.set_option("!safe_pet").accepted);
    let kept: Vec<String> = w
        .option_statements()
        .into_iter()
        .filter_map(|s| s.1)
        .collect();
    assert_eq!(kept, ["pickup_burden:n", "!safe_pet"]);
    let mut start = nethacked_sim::options::NewGameOptions::default();
    for line in &kept {
        assert!(start.set(line).accepted, "{line}");
    }
    assert_eq!(start.options.pickup_burden, 3);
    assert!(!start.options.safe_pet);
}

// C: cmd.c cmdq_add_ec, cmdq_pop, yn_function
#[test]
fn a_queued_command_takes_its_object_and_answer_from_the_queue_or_the_player() {
    let mut w = one_hero::new(1);
    let dagger = carry(&mut w, K::DAGGER, 1);
    let letter = w.inv_letter(dagger);
    w.cmdq_add(Cq::Canned, Queued::Command(Canned::Drop));
    w.cmdq_add(Cq::Canned, Queued::Key(letter));
    w.step_player_action(ActionAst::Wait);
    assert!(on_floor(&w, dagger));

    let apple = carry(&mut w, K::APPLE, 1);
    w.cmdq_add(Cq::Canned, Queued::Command(Canned::Drop));
    w.cmdq_add(Cq::Canned, Queued::UserInput);
    w.step_player_action(ActionAst::Wait);
    let row = index(&w, apple);
    answer(&mut w, Reply::Picks(vec![(row, 0)]));
    assert!(on_floor(&w, apple));

    let here = w.hero_coord();
    w.level.set_tile(
        here,
        Tile::Fountain {
            looted: false,
            warned: false,
            blessed: false,
        },
    );
    let turn = w.scheduler.turn;
    w.cmdq_add(Cq::Canned, Queued::Action(ActionAst::Quaff(None)));
    w.cmdq_add(Cq::Canned, Queued::Key('y'));
    w.step_player_action(ActionAst::Search);
    assert!(w.pending.is_none(), "the queue has the yes");
    assert!(w.scheduler.turn > turn);

    let wand = carry(&mut w, K::WAN_LIGHT, 1);
    let i = index(&w, wand);
    w.cmdq_add(Cq::Canned, Queued::Action(ActionAst::BreakWand(i)));
    w.cmdq_add(Cq::Canned, Queued::Key('y'));
    w.step_player_action(ActionAst::Wait);
    assert!(
        w.pending.is_some(),
        "paranoid_query takes no key of a queue"
    );
    w.cmdq_clear(Cq::Canned);
    answer(&mut w, Reply::Yes);
    assert!(!w.invent().contains(&wand));
}

// C: do.c menu_drop; shk.c sellobj
#[test]
fn an_offer_in_the_middle_of_a_drop_goes_on_and_all_holds_for_the_rest() {
    let (mut w, _) = store(0);
    let axes = [K::PICK_AXE, K::DWARVISH_MATTOCK].map(|k| carry(&mut w, k, 1));
    let picks = axes.map(|a| (index(&w, a), 0)).to_vec();
    let (gold, turn) = (w.player_gold, w.scheduler.turn);
    w.step_player_action(ActionAst::DropSome { picks });
    assert!(matches!(w.pending, Some(PendingQuestion::Sell(_))));
    assert_eq!(
        w.pending_question().unwrap().kind,
        QuestionKind::YesNoAllQuit
    );
    assert_eq!(w.scheduler.turn, turn);
    answer(&mut w, Reply::All);
    assert!(w.pending.is_none(), "the second sale is not asked about");
    assert!(axes.iter().all(|&a| on_floor(&w, a)));
    assert!(w.player_gold > gold);
    assert_eq!(w.scheduler.turn, turn + 1, "one move for the whole D");
}

// C: pickup.c pickup, lift_object
#[test]
fn an_automatic_pickup_that_asks_goes_on_without_a_move() {
    let mut w = one_hero::new(1);
    let here = w.hero_coord();
    let heavy = floor(&mut w, K::ROCK, 200, here);
    let dagger = floor(&mut w, K::WAN_LIGHT, 1, here);
    let turn = w.scheduler.turn;
    let (picks, mut events) = (vec![(heavy, 0), (dagger, 0)], Vec::new());
    w.auto_pickup(picks, AfterPickup::Nothing, &mut events);
    assert!(
        matches!(w.pending, Some(PendingQuestion::Lift(_))),
        "{events:?}"
    );
    answer(&mut w, Reply::No);
    assert!(w.pending.is_none());
    assert!(w.invent().contains(&dagger) && on_floor(&w, heavy));
    assert_eq!(w.scheduler.turn, turn);
}

// C: cmd.c getdir
#[test]
fn a_far_square_for_a_direction_says_which_click_it_was() {
    let mut w = one_hero::new(1);
    let u = w.hero_coord();
    let far = nethacked_types::Coord::new(u.x + 3, u.y).unwrap();
    let got = w.getdir_click(Reply::Position(far), &mut Vec::new());
    assert_eq!(got, Some((3, 0, 0, Some(2))));
}
