//! What `^A` and a count do with a command that failed, that asks, or that only a frontend
//! has (F237, F239), and the end of `learn` behind a question (F224).

use nethacked_core::Reply;
use nethacked_data::{ItemKindId as K, Prop, WornMask};
use nethacked_sim::cmdq::Cq;
use nethacked_sim::ecmd::Typed;
use nethacked_sim::{ActionAst, Buc, Coord, SimulationWorld};

use crate::m8b_gate1_pack_tests::{answer, asked, loaded};
use crate::y1_form_tests::pack_hero;
use crate::y4_shop_calls_tests::{anger, shop, unpaid};
use pack_hero::{act, carry_spe, hero, index};

fn repeats(w: &SimulationWorld) -> bool {
    w.moveloop.queue.peek(Cq::Repeat).is_some()
}

// C: cmd.c rhack, reset_cmd_vars; wield.c dowield, doswapweapon; dokick.c dokick
#[test]
fn a_command_that_failed_is_not_repeated() {
    let mut w = hero();
    let sword = carry_spe(&mut w, K::LONG_SWORD, Buc::Uncursed, 0);
    let wield = ActionAst::Wield(index(&w, sword));
    act(&mut w, wield.clone());
    assert!(repeats(&w));
    let said = act(&mut w, wield.clone());
    assert_eq!(said, ["You are already wielding that!"]);
    assert!(!repeats(&w), "ECMD_FAIL");
    let said = act(&mut w, ActionAst::Repeat);
    assert_eq!(said, ["There is no command available to repeat."]);
    act(&mut w, ActionAst::WieldHands);
    let said = act(&mut w, ActionAst::WieldHands);
    assert!(said[0].contains("already bare"), "{said:?}");
    assert!(repeats(&w), "ECMD_OK");
    act(&mut w, ActionAst::CastAsk(0));
    assert!(!repeats(&w), "she knows no spell");
    let worn = carry_spe(&mut w, K::LEATHER_ARMOR, Buc::Uncursed, 0);
    w.setworn(Some(worn), WornMask::W_ARM);
    let i = index(&w, worn);
    act(&mut w, ActionAst::Drop(i));
    assert!(!repeats(&w), "worn");
}

// C: cmd.c do_repeat, whose copy of the queue comes back
#[test]
fn a_command_that_fails_as_it_is_repeated_is_kept() {
    let mut w = hero();
    let sword = carry_spe(&mut w, K::LONG_SWORD, Buc::Uncursed, 0);
    let i = index(&w, sword);
    act(&mut w, ActionAst::Wield(i));
    for _ in 0..2 {
        let said = act(&mut w, ActionAst::Repeat);
        assert_eq!(said, ["You are already wielding that!"]);
    }
}

// C: apply.c use_whip and the others, whose getdir was escaped; lock.c pick_lock
#[test]
fn a_direction_that_is_not_given_ends_the_repeating_of_some() {
    for (tool, kept) in [(K::BULLWHIP, false), (K::SKELETON_KEY, true)] {
        for reply in [Reply::Quit, Reply::Text("5".into())] {
            let mut w = hero();
            let tool = carry_spe(&mut w, tool, Buc::Uncursed, 0);
            let i = index(&w, tool);
            act(&mut w, ActionAst::Apply(i));
            while asked(&w) != "In what direction?" {
                assert!(w.hero_coord() == HERE && asked(&w).is_empty());
                act(&mut w, ActionAst::Apply(i)); // it was to be wielded first
            }
            answer(&mut w, reply.clone());
            assert_eq!(repeats(&w), kept, "{reply:?}");
        }
    }
}

const HERE: Coord = Coord::new_unchecked(10, 5);

/// The rest of a count until something is asked or it is over.
fn goes_on(w: &mut SimulationWorld) {
    while let Some(Typed::Action(action)) = w.counted_again() {
        act(w, action);
    }
}

// C: allmain.c moveloop_core, which runs `gc.cmd_key` again; apply.c use_camera
#[test]
fn a_counted_command_asks_each_time_and_its_rest_is_saved() {
    let mut w = hero();
    let camera = carry_spe(&mut w, K::EXPENSIVE_CAMERA, Buc::Uncursed, 9);
    let apply = ActionAst::Apply(index(&w, camera));
    w.count_command(Typed::Action(apply.clone()), 3);
    act(&mut w, apply.clone());
    for left in [8, 7, 6] {
        goes_on(&mut w);
        assert_eq!(asked(&w), "In what direction?", "{left}");
        w = loaded(&w);
        answer(&mut w, Reply::Text("l".into()));
        assert_eq!(w.arena.items[camera].enchantment, left);
    }
    goes_on(&mut w);
    assert_eq!((asked(&w), w.moveloop.multi), (String::new(), 0));
    // an escaped one ends it
    w.count_command(Typed::Action(apply.clone()), 3);
    act(&mut w, apply);
    answer(&mut w, Reply::Quit);
    assert_eq!((w.counted_again(), w.moveloop.multi), (None, 0));
    assert!(!repeats(&w));
}

// C: cmd.c do_repeat; allmain.c moveloop_core
#[test]
fn a_frontends_own_command_is_counted_and_repeated() {
    let mut w = hero();
    for kind in [K::DAGGER, K::MACE] {
        carry_spe(&mut w, kind, Buc::Uncursed, 0);
    }
    act(&mut w, ActionAst::Search);
    w.record_client("zap a".into());
    assert_eq!(w.repeated_client(), Some("zap a"));
    let turn = w.scheduler.turn;
    act(&mut w, ActionAst::Repeat);
    assert_eq!(
        (w.scheduler.turn, w.moveloop.queue.in_doagain()),
        (turn, false)
    );
    assert_eq!(w.repeated_client(), Some("zap a"), "the frontend runs it");
    let zap = Typed::Client("zap a".into());
    w.count_command(zap.clone(), 2);
    act(&mut w, ActionAst::Drop(1)); // what the command does
    assert_eq!(w.counted_again(), Some(zap));
    act(&mut w, ActionAst::Drop(0));
    assert_eq!(w.counted_again(), None);
    w.record_client("zap a".into());
    w.forget_command();
    assert_eq!(w.repeated_client(), None);
}

// F224. C: spell.c learn: `check_unpaid` comes after `cursed_book`, whose teleport asks
#[test]
fn a_book_cursed_as_she_learns_is_charged_after_the_teleport() {
    let (mut w, shk) = shop();
    let book = unpaid(&mut w, shk, K::SPE_FORCE_BOLT, Buc::Cursed, 0);
    w.hero_props.get_mut(Prop::TeleportControl).extrinsic = 1;
    (w.spells.spbook.book, w.spells.spbook.delay) = (Some(book), -1);
    let i = index(&w, book);
    act(&mut w, ActionAst::Read(i));
    assert_eq!(asked(&w), "Where do you want to be teleported?");
    assert_eq!((anger(&w, shk).3, w.spells.spl_book.len()), (0, 1));
    let mut w = loaded(&w);
    answer(&mut w, Reply::Quit);
    assert!(anger(&w, shk).3 > 0, "the fee of the library");
    assert_eq!(w.spells.spbook.book, None);
}

// C: eat.c lesshungry: `gm.multi = -2` takes the place of the count
#[test]
fn a_counted_meal_ends_when_she_is_nearly_full() {
    let mut w = hero();
    let opener = carry_spe(&mut w, K::TIN_OPENER, Buc::Blessed, 0);
    w.set_uwep(Some(opener));
    let spinach = carry_spe(&mut w, K::TIN, Buc::Blessed, 1);
    w.arena.items[spinach].quantity = 3;
    w.player_nutrition = 1000;
    let eat = ActionAst::Eat(index(&w, spinach));
    w.count_command(Typed::Action(eat.clone()), 3);
    act(&mut w, eat);
    assert_eq!(asked(&w), "Eat it?");
    let said = answer(&mut w, Reply::Yes);
    let full = "You're having a hard time getting all of it down.";
    assert!(said.iter().any(|l| l == full), "{said:?}");
    assert_eq!((w.counted_again(), w.moveloop.multi), (None, 0));
    assert_eq!(w.arena.items[spinach].quantity, 2);
}
