//! M8a Y1: what gate 1's review found in the look at the hero, the map of a
//! hallucinating hero, the end of a game and the names of the first times.

use nethacked_arena::{ActorId, MApType};
use nethacked_core::ActionAst;
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, Prop};
use nethacked_dungeon::Shown;
use nethacked_i18n::monnam::display::{Helper, Word};
use nethacked_sim::insight::Final;
use nethacked_sim::world::SimulationWorld;
use nethacked_sim::GameEvent;
use nethacked_types::{Buc, Coord, Locale, TrapRecord, TrapType};

use crate::shk_keeper_tests::{keeper_at_post, said};
use crate::y1_form_tests::{in_form, pack_hero};
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;

use pack_hero::{carry_spe, hero, index};
use walk::{grant, spawn};

fn hallucinate(w: &mut SimulationWorld) {
    w.hero.afflictions.transient.hallucinating = 1000;
}

/// So many names of monsters are to be imagined.
fn names(w: &SimulationWorld, names: &[&str]) {
    let word = |text: &&str| {
        let text = text.to_string();
        (Helper::RndMonNam, Word { text, code: None })
    };
    w.display.replay_words(names.iter().map(word).collect());
}

fn beside(w: &SimulationWorld) -> Coord {
    let here = w.hero_coord();
    walk::at(here.x + 1, here.y)
}

// C: pager.c self_lookat
#[test]
fn a_look_at_herself_tells_her_race_her_steed_and_her_chain() {
    let mut w = hero();
    let at = beside(&w);
    let pony = spawn(&mut w, M::PONY, at);
    (w.arena.actors[pony].is_tame, w.arena.actors[pony].tameness) = (true, 10);
    w.hero.mount = Some(nethacked_types::MountState { steed_id: pony });
    let ridden = w.self_lookat();
    assert_eq!(ridden, "human valkyrie called wizard, mounted on your pony");
    w.hero.mount = None;
    let ball = carry_spe(&mut w, K::HEAVY_IRON_BALL, Buc::Uncursed, 0);
    w.setworn(Some(ball), nethacked_sim::WornMask::W_BALL);
    let chained = w.self_lookat();
    let want = "human valkyrie called wizard, chained to a heavy iron ball";
    assert_eq!(chained, want);
    w.set_locale(Locale::Uk);
    let chained = w.self_lookat();
    assert!(
        chained.starts_with("валькірія (людина) на ім'я wizard, на ланцюзі: "),
        "{chained}"
    );
}

// C: pager.c self_lookat, senseself; lookat's "[seen: ...]"
#[test]
fn a_look_at_herself_tells_that_she_is_not_seen() {
    let mut w = hero();
    grant(&mut w, Prop::Invis);
    let unseen = "invisible human valkyrie called wizard";
    assert_eq!(w.self_lookat(), unseen);
    assert_eq!(w.self_seen(), "");
    grant(&mut w, Prop::DetectMonsters);
    assert_eq!(w.self_seen(), "monster detection");
    grant(&mut w, Prop::Blinded);
    assert_eq!(w.self_lookat(), unseen, "she senses herself");
    w.hero_props.get_mut(Prop::DetectMonsters).extrinsic = 0;
    assert_eq!(w.self_lookat(), "human valkyrie called wizard");
}

// C: pager.c self_lookat, mhidden_description
#[test]
fn a_look_at_herself_tells_where_she_hides() {
    let hidden = |form: M| {
        let mut w = in_form(form, (38, 40));
        w.plight.uundetected = true;
        w
    };
    let snake = hidden(M::SNAKE).self_lookat();
    assert_eq!(snake, "snake called wizard, hiding under something");
    let mut w = hidden(M::ROCK_PIERCER);
    let piercer = w.self_lookat();
    assert!(piercer.starts_with("rock piercer called wizard, hiding on the "));
    w.plight.uundetected = false;
    let pid = w.player_id;
    let gold = i32::from(K::GOLD_PIECE.obj_index().c_otyp());
    w.arena.actors[pid].mon.pose(MApType::Object, gold as _);
    let posed = w.self_lookat();
    let want = "rock piercer called wizard, mimicking gold pieces";
    assert_eq!(posed, want);
}

/// A mimic beside the hero that plays `kind`, which she sees.
fn mimic_playing(kind: K, telepath: bool) -> (SimulationWorld, ActorId, Coord) {
    let mut w = hero();
    let at = beside(&w);
    let mimic = spawn(&mut w, M::GIANT_MIMIC, at);
    let otyp = kind.obj_index().c_otyp();
    w.arena.actors[mimic].mon.pose(MApType::Object, otyp.into());
    if telepath {
        grant(&mut w, Prop::DetectMonsters);
    }
    hallucinate(&mut w);
    w.vision_recalc();
    w.update_memory();
    (w, mimic, at)
}

// C: pager.c mhidden_description; display.c display_monster
#[test]
fn what_a_sensed_mimic_plays_is_what_the_map_remembers() {
    for kind in [K::DAGGER, K::STATUE] {
        let mut told = std::collections::BTreeSet::new();
        for _ in 0..8 {
            let (mut w, _, at) = mimic_playing(kind, true);
            for _ in 0..told.len() {
                w.update_memory();
            }
            assert!(matches!(w.imagined_at(at), Some(Shown::Monster { .. })));
            let remembered = w.level.imagined_objects[&at];
            assert!(matches!(remembered, Shown::Object { .. }));
            let (look, _) = w.lookat_creature(at).expect("a mimic");
            let (_, plays) = look.split_once(", mimicking ").expect(&look);
            told.insert(plays.to_string());
        }
        assert!(told.len() > 3, "{kind:?}: {told:?}");
    }
}

// C: display.c map_object: an unsensed mimic's object is shown and remembered
#[test]
fn the_object_of_an_unsensed_mimic_is_remembered_as_shown() {
    let (mut w, _, at) = mimic_playing(K::DAGGER, false);
    let shown = w.imagined_at(at);
    assert!(matches!(shown, Some(Shown::Object { .. })));
    assert_eq!(w.level.imagined_objects.get(&at).copied(), shown);
    w.hero.afflictions.transient.hallucinating = 0;
    w.update_memory();
    assert!(w.level.imagined_objects.is_empty());
}

// C: uhitm.c that_is_a_mimic; pager.c object_from_map
#[test]
fn a_mimic_that_plays_a_fruit_has_the_fruits_name() {
    let mut w = hero();
    let at = beside(&w);
    let mimic = spawn(&mut w, M::GIANT_MIMIC, at);
    let fruit = w.progress.history.fruits.current;
    let otyp = K::SLIME_MOLD.obj_index().c_otyp();
    let m = &mut w.arena.actors[mimic].mon;
    m.pose(MApType::Object, otyp.into());
    m.mcorpsenm = Some(fruit as _);
    w.vision_recalc();
    w.update_memory();
    let told = pack_hero::act(&mut w, ActionAst::Move(nethacked_types::Direction::East));
    let line = "That slime mold is a giant mimic!";
    assert!(told.iter().any(|l| l.contains(line)), "{told:?}");
}

// C: end.c really_done: urealtime.realtime += finish_time - start_timing
#[test]
fn the_time_played_is_settled_at_the_end() {
    let mut w = hero();
    w.clock.now = Some(5_000);
    let time = &mut w.progress.history.urealtime;
    (time.realtime, time.start_timing) = (100, Some(4_000));
    w.end_game(nethacked_sim::EndHow::Quit, Default::default());
    assert_eq!(w.progress.history.urealtime.realtime, 1_100);
}

// C: insight.c status_enlightenment: one x_monnam for the holder
#[test]
fn the_one_who_holds_her_is_imagined_once() {
    let mut w = hero();
    let at = beside(&w);
    let holder = spawn(&mut w, M::OWLBEAR, at);
    w.plight.ustuck = Some(holder);
    hallucinate(&mut w);
    w.vision_recalc();
    names(&w, &["bogon", "grue"]);
    let page = w.enlightenment(true, true, Final::InProgress, &mut Vec::new());
    let GameEvent::Page { lines: page, .. } = page else {
        panic!("not a page: {page:?}");
    };
    assert!(
        page.iter().any(|l| l.contains("held by a bogon")),
        "{page:?}"
    );
    assert_eq!(w.display.word_replay_state(), (None, 1));
}

// C: priest.c priest_talk: the name is made at the first time only
#[test]
fn a_priest_is_named_in_the_chronicle_at_the_first_talk_only() {
    let left = |gnostic: u32| {
        let mut w = hero();
        let at = beside(&w);
        let priest = spawn(&mut w, M::ALIGNED_CLERIC, at);
        w.arena.actors[priest].mon.epri = Some(Default::default());
        w.arena.actors[priest].mon.ispriest = true;
        w.conducts.gnostic = gnostic as _;
        hallucinate(&mut w);
        names(&w, &["grue"; 5]);
        w.priest_talk(priest, &mut Vec::new());
        w.display.word_replay_state().1
    };
    assert_eq!(left(1), left(0) + 1);
}

// C: do_wear.c Helmet_on: uarmh is read again after uchangealign
#[test]
fn a_helm_lost_as_her_alignment_turned_is_not_cursed() {
    let mut lost = 0;
    for seed in 0..60 {
        let mut w = hero();
        one_hero::dice(&mut w, seed);
        let heart = carry_spe(&mut w, K::ART_HEART_OF_AHRIMAN, Buc::Uncursed, 0);
        let i = index(&w, heart);
        w.step_player_action(ActionAst::Invoke(i));
        let here = w.hero_coord();
        let trap = TrapRecord::new(TrapType::Polymorph, here);
        w.level.traps.insert(here, trap);
        let helm = carry_spe(&mut w, K::HELM_OF_OPPOSITE_ALIGNMENT, Buc::Uncursed, 0);
        let i = index(&w, helm);
        let mut told = said(&w.step_player_action(ActionAst::Wear(i)));
        told.extend(said(&w.step_player_action(ActionAst::Wait)));
        let glows = told.iter().any(|l| l.contains("glows black"));
        if w.owornmask(helm).bits() == 0 && w.arena.items.contains_key(helm) && w.hero.upolyd() {
            lost += 1;
            assert!(!glows, "{seed}: {told:?}");
            assert_eq!(w.arena.items[helm].buc, Buc::Uncursed, "{seed}");
        }
    }
    assert!(lost > 0);
}

// C: do_name.c x_monnam: a keeper's true name is shkname's, which imagines
// another keeper from the game's stream
#[test]
fn a_keeper_named_exactly_is_imagined_from_the_games_stream() {
    let (mut w, shk) = keeper_at_post();
    let trapper = w
        .ruleset
        .monsters
        .iter()
        .position(|d| d.id == Some(M::TRAPPER));
    w.hero.set_form(trapper.unwrap(), 1000, 500);
    let pid = w.player_id;
    (w.arena.actors[pid].hp, w.arena.actors[pid].max_hp) = (1000, 1000);
    let mut names = std::collections::BTreeSet::new();
    for hallu in [0, 1000, 1000, 1000, 1000] {
        w.hero.afflictions.transient.hallucinating = hallu;
        w.plight.uundetected = true;
        let m = &mut w.arena.actors[shk];
        m.is_peaceful = false;
        let to = w.hero_coord();
        (w.arena.actors[shk].mon.mux, w.arena.actors[shk].mon.muy) = (to.x as i16, to.y as i16);
        let mut events = Vec::new();
        w.mattacku(shk, &mut events);
        let told = said(&events);
        let line = told.iter().find_map(|l| l.strip_prefix("Wait, "));
        let line = line.unwrap_or_else(|| panic!("{told:?}"));
        names.insert(line.split('!').next().unwrap().to_string());
    }
    assert!(names.contains("Holmavik") && names.len() > 2, "{names:?}");
}
