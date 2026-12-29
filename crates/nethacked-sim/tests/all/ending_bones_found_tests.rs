//! The bones a later hero finds: C bones.c `getbones`, restore.c `getlev` with `ghostly`.

use nethacked_arena::{ActorRecord, ItemLocation, ItemRecord};
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M};
use nethacked_sim::bones::BonesBody;
use nethacked_sim::carry_over::{utotype, Goto};
use nethacked_sim::{ActionAst, EndHow, GameEvent, Killer, SimulationWorld};
use nethacked_types::{Buc, Direction, Locale};
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;

const LEVEL: (i16, i16) = (0, 9);

/// The bones a hero left on `LEVEL`, by the name of their file.
fn left() -> (String, BonesBody) {
    for seed in 0..60 {
        let mut w = one_hero::new(seed);
        arrive(&mut w);
        w.end_game(EndHow::Starving, Killer::by("starvation"));
        let id = w.bonesid(w.u_uz());
        if let Ok(Some(body)) = w.open_bones(&id, &mut Vec::new()) {
            return (id, body);
        }
    }
    panic!("no bones in 60 games");
}

/// She goes to `LEVEL`.
fn arrive(w: &mut SimulationWorld) -> Vec<GameEvent> {
    w.set_locale(Locale::En);
    w.carry.goto = Goto {
        utotype: utotype::DEFERRED,
        utolev: LEVEL,
        ..Goto::default()
    };
    w.step_menu_requested(ActionAst::Wait)
}

fn said(events: &[GameEvent], what: &str) -> bool {
    let line = |e: &GameEvent| matches!(e, GameEvent::LogMessage { text } if text.contains(what));
    events.iter().any(line)
}

/// A hero of `seed` to whom the host gives `body` under `id`, on `LEVEL`.
fn finds(seed: u64, id: &str, body: &BonesBody) -> (SimulationWorld, Vec<GameEvent>) {
    let mut w = one_hero::new(seed + 1000);
    w.keep_bones(id, body, &mut Vec::new());
    let events = arrive(&mut w);
    (w, events)
}

/// The first hero who finds `body`.
fn found(id: &str, body: &BonesBody) -> (SimulationWorld, Vec<GameEvent>) {
    let taken = |e: &GameEvent| matches!(e, GameEvent::BonesTaken { .. });
    let mut games = (0..60).map(|seed| finds(seed, id, body));
    games
        .find(|(_, e)| e.iter().any(taken))
        .expect("one in three")
}

// C: bones.c getbones: the level, the ghost, the record; the file is gone; every number is new
#[test]
fn a_later_hero_finds_the_level_once() {
    let (id, body) = left();
    let (w, _) = found(&id, &body);
    assert!(w.bones_file(&id).is_none());
    assert_eq!(w.progress.history.roleplay.numbones, 1);
    assert_eq!(w.level.bonesinfo.len(), 1);
    let ghost = w.arena.actors.values().find(|a| a.mon.ebones.is_some());
    assert!(ghost.expect("the ghost").mon.mgivenname.is_some());
    let mut ids: Vec<u32> = w.arena.items.values().map(|i| i.obj.o_id).collect();
    ids.extend(
        w.arena
            .actors
            .iter()
            .filter(|(id, _)| *id != w.player_id)
            .map(|(_, a)| a.mon.m_id),
    );
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count);
    assert!(ids.iter().all(|id| *id < w.ident));
}

// C: bones.c getbones: until she comes to the level, bones change nothing
#[test]
fn bones_change_nothing_before_the_level() {
    let (id, body) = left();
    let (mut with, mut without) = (one_hero::new(5), one_hero::new(5));
    with.keep_bones(&id, &body, &mut Vec::new());
    for _ in 0..30 {
        with.step_menu_requested(ActionAst::Wait);
        without.step_menu_requested(ActionAst::Wait);
    }
    assert_eq!(with.rng, without.rng);
}

// C: bones.c resetobjs: an artifact of this game is a plain thing in the bones; one it has
// not seen exists from now on
#[test]
fn an_artifact_that_exists_is_plain_in_the_bones() {
    let (id, mut body) = left();
    let floor = |l: &ItemLocation| matches!(l, ItemLocation::Floor(_));
    let mut items = body
        .level
        .items
        .iter_mut()
        .filter(|(_, i)| floor(&i.location));
    let mut sting = one_hero::new(1);
    let made = sting.arena.items.values().next().cloned();
    let (_, item) = items.next().expect("a thing on the floor");
    *item = ItemRecord {
        location: item.location.clone(),
        ..made.expect("her weapon")
    };
    item.name = "long sword".into();
    item.artifact_id = Some("ART_EXCALIBUR".into());
    item.obj.oname = Some("Excalibur".into());
    let art = |w: &SimulationWorld| {
        let mut items = w.arena.items.values();
        items.any(|i| i.obj.oname.as_deref() == Some("Excalibur"))
    };
    let (w, _) = found(&id, &body);
    assert!(art(&w) && w.arena.artiexist.contains("ART_EXCALIBUR"));
    sting.arena.artiexist = w.arena.artiexist.clone();
    let plain = (0..60).find_map(|seed| {
        let mut w = one_hero::new(seed + 1000);
        w.arena.artiexist = sting.arena.artiexist.clone();
        w.keep_bones(&id, &body, &mut Vec::new());
        arrive(&mut w);
        (w.progress.history.roleplay.numbones == 1).then_some(w)
    });
    assert!(!art(&plain.expect("one in three")));
}

// C: restore.c restmon: what this game has genocided is not there
#[test]
fn a_genocided_ghost_is_gone() {
    let (id, body) = left();
    let gone = (0..60).find_map(|seed| {
        let mut w = one_hero::new(seed + 1000);
        w.genocide(M::GHOST);
        w.keep_bones(&id, &body, &mut Vec::new());
        arrive(&mut w);
        (w.progress.history.roleplay.numbones == 1).then_some(w)
    });
    let w = gone.expect("one in three");
    assert!(!w
        .arena
        .actors
        .values()
        .any(|a| a.hp > 0 && a.mon.ebones.is_some()));
}

// C: bones.c getbones; restore.c trickery: a cut file is refused, another level's ends the game
#[test]
fn a_bad_file_gives_c_s_line_and_a_wrong_one_ends_the_game() {
    let (id, body) = left();
    let mut keeper = one_hero::new(1);
    keeper.keep_bones(&id, &body, &mut Vec::new());
    let file = keeper.bones_file(&id).expect("kept").to_string();
    keeper.keep_bones("D0.8", &body, &mut Vec::new());
    let other = keeper.bones_file("D0.8").expect("kept").to_string();
    let (mut refused, mut tricked) = (0, 0);
    for seed in 0..20 {
        for (text, wrong) in [(&file[..file.len() / 2], false), (&other[..], true)] {
            let mut w = one_hero::new(seed);
            w.give_bones(&id, text);
            let events = arrive(&mut w);
            if wrong {
                tricked += u32::from(w.ending.game.is_some());
            } else {
                refused += u32::from(w.bones_file(&id).is_none());
                assert_eq!(w.bones_file(&id).is_none(), said(&events, "bones"));
                assert_eq!(w.u_uz().dlevel, LEVEL.1);
            }
        }
    }
    assert!(refused > 0 && tricked > 0, "{refused} {tricked}");
}

// C: bones.c getbones: a whole file with a level no game can hold is as unusable as a cut one
#[test]
fn a_level_no_game_can_hold_is_refused() {
    let (id, body) = left();
    let (mut narrow, mut worm, mut nest) = (body.clone(), body.clone(), body);
    narrow.level.level.tiles.pop();
    worm.level.monsters[0].1.mon.wormno = 255;
    let (item, record) = &mut nest.level.items[0];
    record.location = ItemLocation::InContainer(*item);
    for bad in [narrow, worm, nest] {
        let mut w = one_hero::new(3);
        w.set_locale(Locale::En);
        w.keep_bones(&id, &bad, &mut Vec::new());
        let mut events = Vec::new();
        assert!(matches!(w.open_bones(&id, &mut events), Ok(None)));
        assert!(said(&events, "bones") && w.bones_file(&id).is_none());
    }
}

// C: bones.c getbones: a file of another version of the format, or of other rules, is not read
#[test]
fn a_file_of_another_version_or_of_other_rules_is_refused() {
    let (id, body) = left();
    let mut keeper = one_hero::new(1);
    keeper.keep_bones(&id, &body, &mut Vec::new());
    let file = keeper.bones_file(&id).expect("kept").to_string();
    let (head, rest) = file.split_once('\n').expect("two lines");
    let edits: [fn(&mut serde_json::Value); 2] = [
        |head| head["format"] = 3.into(),
        |head| head["ruleset"]["hash"] = "edited".into(),
    ];
    let opens = |text: &str| {
        let mut w = one_hero::new(3);
        w.set_locale(Locale::En);
        w.give_bones(&id, text);
        let mut events = Vec::new();
        let read = matches!(w.open_bones(&id, &mut events), Ok(Some(_)));
        assert_ne!(read, said(&events, "bones"));
        read
    };
    assert!(opens(&file));
    for edit in edits {
        let mut head: serde_json::Value = serde_json::from_str(head).expect("a header");
        edit(&mut head);
        assert!(!opens(&format!("{head}\n{rest}")), "{head}");
    }
}

// C: do_name.c do_mgivenname, has_ebones; bones.c fix_ghostly_obj, on the way to her pack
#[test]
fn the_dead_keep_their_names_and_their_bows_are_fitted() {
    let (id, mut body) = left();
    let mut any = one_hero::new(1);
    let place = |i: &ItemRecord| matches!(i.location, ItemLocation::Floor(_));
    let things = &mut body.level.items;
    let (_, bow) = things.iter_mut().find(|(_, i)| place(i)).expect("a thing");
    let at = bow.location.clone();
    let made = any
        .ruleset
        .create_item_record_by_id(K::BOW, at, Buc::Uncursed);
    *bow = made.expect("a bow");
    bow.obj.ghostly = true; // as `savebones` leaves all of them
    let (mut w, _) = found(&id, &body);
    let is_dead = |a: &&ActorRecord| a.mon.ebones.is_some();
    let ghost = w.arena.actors.values().find(is_dead).expect("the ghost");
    let (at, mut events) = (ghost.coord, Vec::new());
    w.arena.actors[w.player_id].coord = at.step(Direction::West).expect("on the map");
    w.vision_recalc();
    w.do_mgivenname(at, "Casper", &mut events);
    assert!(said(&events, "will not accept the name Casper."));

    let bows = |w: &SimulationWorld| {
        let mut bows = w
            .arena
            .items
            .iter()
            .filter(|(_, i)| i.obj.ghostly && i.name == "bow");
        bows.next().map(|(id, i)| (id, i.location.clone()))
    };
    let (bow, there) = bows(&w).expect("the dead hero's bow");
    let ItemLocation::Floor(there) = there else {
        panic!("on the floor");
    };
    any = w;
    any.arena.actors.retain(|id, _| id == any.player_id);
    any.arena.actors[any.player_id].coord = there;
    let here = ItemLocation::Floor(there);
    any.arena
        .items
        .retain(|id, i| id == bow || i.location != here);
    let events = any.step_player_action(ActionAst::PickUp);
    assert!(said(&events, "to suit your right hand.") || said(&events, "to suit your left hand."));
    assert!(!any.arena.items[bow].obj.ghostly);
}
