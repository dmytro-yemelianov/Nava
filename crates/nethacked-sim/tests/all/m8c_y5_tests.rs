//! Card Y5: what the final review found in the engine. The day's luck over a save, a death
//! outside the dungeon, what follows a drowning hero's teleport, and mail read in confusion.

use nethacked_arena::ItemLocation;
use nethacked_core::Reply;
use nethacked_data::props::intrinsic::FROMOUTSIDE;
use nethacked_data::{ItemKindId as K, Prop, WornMask};
use nethacked_sim::insight::Final;
use nethacked_sim::progress::{A_CON, A_STR};
use nethacked_sim::{ActionAst, Buc, Coord, EndHow, GameEvent, SimulationWorld, Tile};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[allow(dead_code)]
#[path = "support/pack_hero.rs"]
mod pack_hero;

use pack_hero::{act, carry_spe, hero, index, new_object};

const FRIDAY: i64 = 1_794_528_000; // 2026-11-13, no full moon
const FULL_MOON: i64 = 1_795_564_800; // 2026-11-25, a Wednesday
const HERE: Coord = Coord::new_unchecked(10, 5);
const THERE: Coord = Coord::new_unchecked(12, 3);

fn answer(w: &mut SimulationWorld, reply: Reply) -> Vec<String> {
    act(w, ActionAst::Answer(reply))
}

fn asked(w: &SimulationWorld) -> String {
    w.pending_question().map(|q| q.text).unwrap_or_default()
}

fn loaded(w: &SimulationWorld) -> SimulationWorld {
    let saved = w.to_save_json().expect("save");
    SimulationWorld::from_save_json(&saved, w.ruleset.clone(), &w.ruleset_ref).expect("load")
}

// GR39-1. C: save.c dosave0; allmain.c moveloop_preamble; attrib.c change_luck
#[test]
fn a_restored_game_takes_the_days_luck_back_and_gives_it_again() {
    for (day, luck, after) in [
        (FRIDAY, 10, 9),
        (FRIDAY, 3, 3),
        (FULL_MOON, -10, -9),
        (FULL_MOON, 10, 10),
    ] {
        let mut w = hero();
        w.start_session(day);
        w.player_luck = luck;
        let mut w = loaded(&w);
        w.start_session(day);
        assert_eq!(w.player_luck, after, "{day} {luck}");
    }
}

// GR39-2. C: teleport.c level_tele; insight.c background_enlightenment; dungeon.c print_mapseen
#[test]
fn a_death_outside_the_dungeon_is_on_no_level_of_it() {
    for (to, place) in [("-10", "on level -10."), ("-3", "on level 0.")] {
        let mut w = hero();
        w.init_mapseen(w.u_uz());
        let ring = carry_spe(&mut w, K::RIN_TELEPORT_CONTROL, Buc::Uncursed, 0);
        w.setworn(Some(ring), WornMask::W_RINGL);
        let scroll = carry_spe(&mut w, K::SCR_TELEPORTATION, Buc::Cursed, 0);
        let scroll = index(&w, scroll);
        act(&mut w, ActionAst::Read(scroll));
        answer(&mut w, Reply::Text(to.into()));
        let how = w.game_end().expect("she died").how;
        assert_eq!(how, EndHow::Died);
        let page = w.enlightenment(true, true, Final::of(how), &mut Vec::new());
        let GameEvent::Page { lines, .. } = page else {
            panic!("no page");
        };
        let was = format!("in the Dungeons of Doom, {place}");
        assert!(lines.iter().any(|l| l.ends_with(&was)), "{lines:?}");
        let rows = w.overview_rows(2, how as i32);
        let text: Vec<_> = rows.into_iter().map(|r| r.text).collect();
        assert!(text.iter().any(|l| l.contains("Level 1")), "{text:?}");
        let hers = |l: &String| l.contains("You were here") || l.contains("you, ");
        assert!(!text.iter().any(hers), "{text:?}");
    }
}

/// She levitates over a pool for one turn more, and teleports where she likes; `load` things
/// of `kind` are in her pack.
fn over_water(load: usize, kind: K) -> SimulationWorld {
    let mut w = hero();
    w.level.set_tile(HERE, Tile::Pool);
    w.set_intrinsic(Prop::Teleport, FROMOUTSIDE);
    w.set_intrinsic(Prop::TeleportControl, FROMOUTSIDE);
    w.arena.actors[w.player_id].level = 14;
    w.player_pw = 100;
    for _ in 0..load {
        carry_spe(&mut w, kind, Buc::Uncursed, 0);
    }
    w.set_itimeout(Prop::Levitation, 1);
    w
}

const WHERE: &str = "Where do you want to be teleported?";

fn has(lines: &[String], word: &str) -> usize {
    lines.iter().filter(|l| l.contains(word)).count()
}

// GR39-3. C: trap.c float_down, whose pickup(1) comes after the one of the teleport
#[test]
fn the_landing_goes_on_after_the_question_of_the_teleport() {
    for save in [false, true] {
        let again = |w: SimulationWorld| if save { loaded(&w) } else { w };
        let mut w = over_water(2, K::PLATE_MAIL); // 900 of 975
        w.options.autopickup = true;
        w.options.pickup_burden = 0;
        for _ in 0..2 {
            let at = ItemLocation::Floor(THERE);
            new_object(&mut w, K::PLATE_MAIL, at, Buc::Uncursed, 0);
        }
        act(&mut w, ActionAst::Wait);
        assert!(asked(&w).contains(WHERE), "{:?}", asked(&w));
        let mut w = again(w);
        answer(&mut w, Reply::Position(THERE));
        assert_eq!(w.hero_coord(), THERE);
        // each mail in turn: the first pickup, and then float_down's own
        let mut questions = 0;
        while w.pending_question().is_some() && questions < 9 {
            assert!(asked(&w).contains("lifting"), "{:?}", asked(&w));
            questions += 1;
            w = again(w);
            answer(&mut w, Reply::No);
        }
        assert_eq!(questions, 4, "save {save}");
    }
}

// GR39-4. C: trap.c float_down, encumber_msg after drown
#[test]
fn her_load_is_told_after_the_teleport_of_the_drowning_hero() {
    let slowed = "Your movements are slowed slightly because of your load.";
    // 1000 while she levitates, 650 after it
    let weak = |load, kind| {
        let mut w = over_water(load, kind);
        (w.progress.attr_base[A_STR], w.progress.attr_base[A_CON]) = (12, 12);
        w
    };
    let mut w = weak(2, K::PLATE_MAIL); // 900: burdened
    let said = act(&mut w, ActionAst::Wait);
    assert!(asked(&w).contains(WHERE), "{said:?}");
    assert_eq!(has(&said, "load"), 0, "{said:?}");
    let said = answer(&mut w, Reply::Position(THERE));
    assert_eq!(has(&said, slowed), 1, "{said:?}");
    // she stays in the water, and drops what keeps her there
    let mut w = weak(20, K::WAR_HAMMER); // 1000: stressed, until one is dropped
    act(&mut w, ActionAst::Wait);
    let said = answer(&mut w, Reply::Quit);
    assert!(w.game_end().is_none() && w.hero_coord() != HERE, "{said:?}");
    assert_eq!((has(&said, slowed), has(&said, "load")), (1, 1), "{said:?}");
}

// GR39-8. C: read.c doread, `confused = FALSE` for a scroll of mail
#[test]
fn mail_is_read_as_if_she_were_not_confused() {
    let mut w = hero();
    w.make_confused(50, false, &mut Vec::new());
    let read = |w: &mut SimulationWorld, kind| {
        let scroll = carry_spe(w, kind, Buc::Uncursed, 1);
        let scroll = index(w, scroll);
        act(w, ActionAst::Read(scroll))
    };
    let said = read(&mut w, K::SCR_MAIL);
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(said[0], "As you read the scroll, it disappears.");
    assert!(said[1].contains("junk mail"), "{said:?}");
    let said = read(&mut w, K::SCR_LIGHT);
    assert_eq!(has(&said, "Being confused"), 1, "{said:?}");
}
