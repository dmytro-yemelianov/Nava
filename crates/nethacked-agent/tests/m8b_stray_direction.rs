//! A key that is no direction, at a direction the agent asks: the command goes on as for
//! Escape, after C's line of it.

use nethacked_agent::{AgentSession, Answer, Command, Reply};
use nethacked_arena::{ItemId, ItemLocation};
use nethacked_data::ItemKindId as K;
use nethacked_types::{Buc, Locale};

fn session() -> AgentSession {
    let mut s = AgentSession::new(5).unwrap();
    s.set_locale(Locale::En).unwrap();
    // nothing walks in while the turn passes
    let me = s.world().player_id;
    s.world_mut().arena.actors.retain(|id, _| id == me);
    assert!(s.world_mut().set_option("!cmdassist").accepted);
    s
}

/// A new stack of `n` of `kind` in the hero's pack, and its letter.
fn carry(s: &mut AgentSession, kind: K, n: u32) -> (ItemId, char) {
    let w = s.world_mut();
    let loc = ItemLocation::CarriedBy(w.player_id);
    let record = w.ruleset.create_item_record_by_id(kind, loc, Buc::Uncursed);
    let mut item = record.unwrap();
    item.quantity = n;
    let id = w.arena.spawn_item(item);
    (id, w.inv_letter(id))
}

fn done(reply: Reply) -> Vec<String> {
    match reply {
        Reply::Done { messages, .. } => messages,
        other => panic!("{other:?}"),
    }
}

const STRAY: &str = "What a strange direction!";

// C: cmd.c getdir; zap.c dozap
#[test]
fn a_stray_key_at_a_zap_spends_the_charge_as_escape_does() {
    let zapped = |answer: Answer| {
        let mut s = session();
        let (wand, letter) = carry(&mut s, K::WAN_STRIKING, 1);
        let spe = s.world().arena.items[wand].enchantment;
        let said = done(s.command(Command::Zap, &[Answer::Item(letter), answer]));
        let w = s.world();
        let left = w.arena.items[wand].enchantment;
        assert_eq!(left, spe - 1);
        (said, w.scheduler.turn, s.messages())
    };
    let (escape, turn, _) = zapped(Answer::Cancel);
    let (stray, stray_turn, ring) = zapped(Answer::Text("x".into()));
    assert_eq!(stray_turn, turn);
    assert_eq!(stray[0], STRAY);
    assert_eq!(stray[1..], escape[..]);
    assert!(escape[0].ends_with("glows and fades."), "{escape:?}");
    let at = |line: &str| ring.iter().position(|m| m == line).unwrap();
    assert!(at(STRAY) < at(&escape[0]), "{ring:?}");
}

// C: dothrow.c dofire, throw_obj
#[test]
fn a_stray_key_at_a_fire_keeps_what_fire_assist_did_before_it() {
    let fired = |answer: Answer| {
        let mut s = session();
        let (bow, _) = carry(&mut s, K::BOW, 1);
        let (arrows, _) = carry(&mut s, K::ARROW, 10);
        s.world_mut().set_uquiver(Some(arrows));
        let turn = s.world().scheduler.turn;
        let said = done(s.command(Command::Fire, &[answer]));
        assert_eq!(s.world().uwep(), Some(bow));
        assert_eq!(s.world().arena.items[arrows].quantity, 10);
        (said, s.world().scheduler.turn - turn)
    };
    let (escape, turns) = fired(Answer::Cancel);
    let (stray, stray_turns) = fired(Answer::Text("x".into()));
    assert_eq!(stray_turns, turns);
    assert!(turns > 0);
    // C printed what the queued steps say before it asked
    assert_eq!(stray.last().unwrap(), STRAY);
    assert_eq!(stray[..stray.len() - 1], escape[..]);
}

// C: cmd.c getdir, help_dir
#[test]
fn a_stray_key_shows_the_help_window_before_what_the_cancel_says() {
    let mut s = session();
    assert!(s.world_mut().set_option("cmdassist").accepted);
    let (_, letter) = carry(&mut s, K::WAN_STRIKING, 1);
    let zap = [Answer::Item(letter), Answer::Text("x".into())];
    let Reply::Done {
        messages,
        observation,
        ..
    } = s.command(Command::Zap, &zap)
    else {
        panic!("no zap");
    };
    assert!(messages[0].ends_with("glows and fades."), "{messages:?}");
    assert_eq!(observation.page_after, [0]);
}

// C: dothrow.c dofire
#[test]
fn fire_after_the_swap_to_a_polearm_applies_it() {
    let mut s = session();
    let (pole, _) = carry(&mut s, K::LANCE, 1);
    s.world_mut().set_uswapwep(Some(pole));
    s.world_mut().set_uquiver(None);
    assert!(s.set_option("!autoquiver").accepted);
    assert_eq!(s.world().uswapwep(), Some(pole));
    let said = done(s.command(Command::Fire, &[]));
    assert_eq!(s.world().uwep(), Some(pole));
    assert!(
        said.iter().any(|m| m == "Don't know what to hit."),
        "{said:?}"
    );
}
