//! The debug mode's "Create what kind of monster?" (C read.c `create_particular`), and what a
//! new form's question holds back.

use nethacked_arena::{ActorId, ActorSex, ItemId};
use nethacked_core::{ActionAst, Reply};
use nethacked_data::props::intrinsic::FROMOUTSIDE;
use nethacked_data::{ItemKindId as K, MonsterDef, MonsterSpeciesId as M, Prop, WornMask};
use nethacked_sim::options::PlayMode;
use nethacked_sim::SimulationWorld;
use nethacked_types::{Buc, Locale};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[allow(dead_code)]
#[path = "support/pack_hero.rs"]
mod pack_hero;
use pack_hero::{act, carry_spe, hero, index};

const FIRST: &str = "Create what kind of monster?";
const AGAIN: &str = "Create what kind of monster? [type name or symbol]";

/// The debug mode's hero, who has read a scroll of create monster.
fn reading() -> (SimulationWorld, ItemId) {
    let mut w = hero();
    w.play_mode = PlayMode::Debug;
    let scroll = carry_spe(&mut w, K::SCR_CREATE_MONSTER, Buc::Uncursed, 0);
    let at = index(&w, scroll);
    act(&mut w, ActionAst::Read(at));
    (w, scroll)
}

fn question(w: &SimulationWorld) -> Option<String> {
    w.pending_question().map(|q| q.text)
}

fn types(w: &mut SimulationWorld, line: &str) -> Vec<String> {
    act(w, ActionAst::Answer(Reply::Text(line.into())))
}

fn others(w: &SimulationWorld) -> Vec<ActorId> {
    let you = w.player_id;
    { w.arena.actors.keys() }.filter(|id| *id != you).collect()
}

/// What she is given for `line`, which must end the questions.
fn made(line: &str) -> (SimulationWorld, Vec<ActorId>) {
    let (mut w, scroll) = reading();
    assert_eq!(question(&w).as_deref(), Some(FIRST));
    types(&mut w, line);
    assert_eq!(question(&w), None, "{line}");
    assert!(!w.arena.items_carried_by(w.player_id).contains(&scroll));
    let all = others(&w);
    (w, all)
}

fn def(w: &SimulationWorld, id: ActorId) -> &MonsterDef {
    let species = w.arena.actors[id].species;
    let all = &w.ruleset.monsters;
    { all.iter() }
        .find(|d| Some(d.actor_species()) == species)
        .expect("a species of C")
}

fn kind(w: &SimulationWorld, id: ActorId) -> Option<M> {
    def(w, id).id
}

#[test]
fn the_debug_mode_makes_the_monster_that_is_named() {
    let (w, all) = made("newt");
    assert_eq!(all.len(), 1);
    assert_eq!(kind(&w, all[0]), Some(M::NEWT));
}

#[test]
fn a_number_makes_as_many() {
    let (w, all) = made("3 jackals");
    assert_eq!(all.len(), 3);
    assert!(all.iter().all(|id| kind(&w, *id) == Some(M::JACKAL)));
}

#[test]
fn words_before_the_name_tell_its_temper_and_state() {
    let (w, all) = made("saddled sleeping female tame pony");
    let pony = &w.arena.actors[all[0]];
    assert!(pony.tameness > 0 && pony.mon.msleeping);
    assert_eq!(pony.sex, Some(ActorSex::Female));
    let saddle = w.which_armor(all[0], WornMask::W_SADDLE);
    assert!(saddle.is_some());
    let (w, all) = made("peaceful hill orc");
    assert!(w.arena.actors[all[0]].is_peaceful);
    let (w, all) = made("hostile hill orc");
    assert!(!w.arena.actors[all[0]].is_peaceful);
}

#[test]
fn a_letter_makes_one_of_the_class() {
    let (w, all) = made("d");
    assert_eq!(def(&w, all[0]).glyph, 'd');
}

#[test]
fn a_ukrainian_name_is_read_too() {
    let (mut w, _) = reading();
    w.set_locale(Locale::Uk);
    types(&mut w, "тритон");
    let all = others(&w);
    assert_eq!(kind(&w, all[0]), Some(M::NEWT));
}

#[test]
fn five_bad_names_end_the_questions_and_a_random_monster_comes() {
    let (mut w, _) = reading();
    let said = types(&mut w, "");
    assert_eq!(said, ["Try again (type * for random, ESC to cancel)."]);
    for _ in 0..3 {
        assert_eq!(question(&w).as_deref(), Some(AGAIN));
        let said = types(&mut w, "gribble");
        assert_eq!(said, ["I've never heard of such monsters."]);
        assert!(others(&w).is_empty());
    }
    let said = types(&mut w, "gribble");
    assert!(said.iter().any(|l| l == "That's enough tries!"), "{said:?}");
    assert_eq!((question(&w), others(&w).len()), (None, 1));
}

#[test]
fn escape_leaves_the_kind_to_chance() {
    let (mut w, scroll) = reading();
    act(&mut w, ActionAst::Answer(Reply::Quit));
    assert_eq!((question(&w), others(&w).len()), (None, 1));
    assert!(!w.arena.items_carried_by(w.player_id).contains(&scroll));
}

#[test]
fn what_cannot_be_made_asks_whether_to_force_it() {
    for (reply, comes) in [(Reply::Yes, M::GUARD), (Reply::No, M::HUMAN_ZOMBIE)] {
        let (mut w, _) = reading();
        types(&mut w, "guard");
        let asked = question(&w).expect("a question");
        assert_eq!(asked, "Creating human zombie instead; force guard?");
        act(&mut w, ActionAst::Answer(reply));
        let all = others(&w);
        assert_eq!(kind(&w, all[0]), Some(comes));
    }
}

#[test]
fn the_question_of_a_kind_outlives_a_save() {
    let (w, _) = reading();
    let text = serde_json::to_string(&w).expect("a save");
    let mut w: SimulationWorld = serde_json::from_str(&text).expect("a game");
    types(&mut w, "newt");
    let all = others(&w);
    assert_eq!((question(&w), kind(&w, all[0])), (None, Some(M::NEWT)));
}

/// C potion.c dopotion: the potion is used up after its effect, the question among it.
#[test]
fn a_potion_of_polymorph_is_in_the_pack_until_the_form_is_chosen() {
    let mut w = hero();
    w.hero_props.get_mut(Prop::PolymorphControl).intrinsic = FROMOUTSIDE;
    let potion = carry_spe(&mut w, K::POT_POLYMORPH, Buc::Uncursed, 0);
    let at = index(&w, potion);
    act(&mut w, ActionAst::Quaff(Some(at)));
    assert!(question(&w).is_some());
    assert!(w.arena.items_carried_by(w.player_id).contains(&potion));
    let text = serde_json::to_string(&w).expect("a save");
    let mut w: SimulationWorld = serde_json::from_str(&text).expect("a game");
    types(&mut w, "red dragon");
    assert_eq!(question(&w), None);
    assert!(!w.arena.items_carried_by(w.player_id).contains(&potion));
}
