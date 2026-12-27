//! M8c Y2: what gate 1's review found in the monsters' turns and the commands (GR38-10 to 17).

use nethacked_arena::{ActorId, ItemId, ItemLocation};
use nethacked_core::Reply;
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, Prop, WornMask};
use nethacked_sim::events::BriefGlyph;
use nethacked_sim::options::PlayMode;
use nethacked_sim::question::PendingQuestion;
use nethacked_sim::{ActionAst, Buc, GameEvent, SimulationWorld};
use nethacked_types::{AttackType, DamageType, Direction, Tile};

#[path = "support/made.rs"]
mod made;
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;

use crate::p1_pay_tests::store;
use crate::theft_tests::{attacker, heroine};
use crate::y1_form_tests::pack_hero;
use pack_hero::{act, carry_spe, index};
use walk::{at, grant, HERO};

fn hearty(w: &mut SimulationWorld) {
    let hero = &mut w.arena.actors[w.player_id];
    (hero.hp, hero.max_hp, hero.level) = (900, 900, 14);
}

fn hp(w: &SimulationWorld) -> u32 {
    w.arena.actors[w.player_id].hp
}

fn clock(w: &SimulationWorld) -> (u64, u32) {
    (w.scheduler.turn, w.scheduler.hero_energy)
}

/// What each blow of `mon` that landed did.
fn wounds(events: &[GameEvent], mon: ActorId) -> Vec<u32> {
    let wound = |e: &GameEvent| match e {
        GameEvent::AttackLanded {
            attacker, damage, ..
        } if *attacker == mon => Some(*damage),
        _ => None,
    };
    events.iter().filter_map(wound).collect()
}

/// The kept rest of the asking monster's turn, as a save writes it.
fn asker(w: &SimulationWorld) -> serde_json::Value {
    serde_json::to_value(&w.attack.asker).unwrap()
}

/// She waits beside `mon` until a question stops the turn: its events.
fn until_asked(w: &mut SimulationWorld, mon: ActorId) -> Option<Vec<GameEvent>> {
    for _ in 0..80 {
        hearty(w);
        w.arena.actors.get_mut(mon)?.movement = 12;
        let events = w.step_menu_requested(ActionAst::Wait);
        if w.pending_question().is_some() {
            return Some(events);
        }
    }
    None
}

// GR38-10. C: mhitu.c mattacku (AT_WEAP)
#[test]
fn nobody_throws_from_afar_on_the_rogue_level() {
    for (level, throws) in [("oracle", true), ("rogue", false)] {
        let mut w = walk::room();
        made::stand_at(&mut w, level);
        w.step_player_action(ActionAst::Wait); // she looks round
        let orc = walk::spawn(&mut w, M::HILL_ORC, at(HERO.0 + 5, HERO.1));
        let daggers = walk::give(&mut w, orc, K::DAGGER);
        w.arena.items[daggers].quantity = 9;
        for _ in 0..3 {
            hearty(&mut w);
            w.mattacku(orc, &mut Vec::new());
        }
        // thrown to the last, they would lie as one stack of nine again
        let left = w.arena.items[daggers].quantity;
        assert_eq!(left < 9, throws, "{level}: {left}");
    }
}

// GR38-11. C: uhitm.c mhitm_knockback, trap.c drown, mhitu.c hitmu
#[test]
fn a_blow_into_the_water_hurts_after_she_has_said_where_to() {
    let mut stuns = 0;
    for seed in 0..12 {
        let mut w = heroine();
        one_hero::dice(&mut w, seed);
        grant(&mut w, Prop::Teleport);
        grant(&mut w, Prop::TeleportControl);
        for y in 5..=15 {
            w.level.set_tile(at(HERO.0 - 1, y), Tile::Pool);
        }
        let giant = attacker(&mut w, M::HILL_GIANT, AttackType::Claw, DamageType::Phys);
        w.player_pw = 100;
        until_asked(&mut w, giant).expect("she is knocked into the water");
        assert_eq!(
            (hp(&w), w.stunned()),
            (900, false),
            "no blow before the answer"
        );
        let rest = asker(&w);
        assert!(rest["knocked"].is_number(), "{rest}");
        // the answer comes after a save and a load of the state alone
        w.attack = serde_json::from_str(&serde_json::to_string(&w.attack).unwrap()).unwrap();
        let to = at(HERO.0 + 8, HERO.1 + 3);
        let told = w.step_player_action(ActionAst::Answer(Reply::Position(to)));
        assert!(w.pending_question().is_none() && w.attack.asker.is_none());
        assert_eq!(w.hero_coord(), to);
        assert!(matches!(wounds(&told, giant)[..], [1..=2]), "{told:?}");
        let m = &w.arena.actors[giant].mon;
        assert_eq!((m.mux as usize, m.muy as usize), (to.x, to.y));
        stuns += u32::from(w.stunned());
    }
    assert!((1..12).contains(&stuns), "one in four is stunned: {stuns}");
}

/// A quantum mechanic beside a heroine who controls her teleports.
fn mechanic() -> (SimulationWorld, ActorId) {
    let mut w = heroine();
    grant(&mut w, Prop::TeleportControl);
    let (form, claw) = (M::QUANTUM_MECHANIC, AttackType::Claw);
    let mon = attacker(&mut w, form, claw, DamageType::Teleport);
    (w, mon)
}

// GR38-12. C: mhitu.c hitmu
#[test]
fn a_question_is_not_taken_for_an_older_one_of_another_monster() {
    let (mut old, _) = mechanic();
    // the record of a monster that stands far off
    let (mut w, mon) = mechanic();
    let other = walk::spawn(&mut old, M::NEWT, at(28, 14));
    assert_eq!(other, walk::spawn(&mut w, M::NEWT, at(28, 14)));
    until_asked(&mut w, mon).expect("the touch asks");
    let mut stale = asker(&w);
    stale["mon"] = serde_json::to_value(other).unwrap();
    let (mut w, mon) = mechanic();
    walk::spawn(&mut w, M::NEWT, at(28, 14));
    w.attack.asker = serde_json::from_value(stale).unwrap();
    until_asked(&mut w, mon).expect("the touch asks");
    let rest = asker(&w);
    assert_eq!(rest["mon"], serde_json::to_value(mon).unwrap());
    assert!(
        rest["reach"].is_object() && rest["chugw"].is_array(),
        "{rest}"
    );
    let told = w.step_player_action(ActionAst::Answer(Reply::Position(at(HERO.0, HERO.1))));
    assert!(w.attack.asker.is_none());
    assert!(matches!(wounds(&told, mon)[..], [1..=2]), "{told:?}");
}

/// An angry shopkeeper of another form beside her, who flees, so that `m_move` attacks.
fn keeper(form: M, seed: u64) -> (SimulationWorld, ActorId) {
    let (mut w, shk) = store(0);
    one_hero::dice(&mut w, seed);
    let name = &w.ruleset.monsters.iter().find(|m| m.id == Some(form));
    let name = name.expect("the form").name.clone();
    let hero = w.hero_coord();
    let free = |c: &nethacked_types::Coord| {
        matches!(w.level.get_tile(*c), Tile::Room)
            && !w.arena.actors.values().any(|m| m.coord == *c)
    };
    let beside = hero.neighbors().into_iter().find(free).expect("room");
    let like = w.spawn_monster_by_name(&name, beside).expect("it stands");
    let like = w.arena.actors.remove(like).unwrap();
    let m = &mut w.arena.actors[shk];
    (m.species, m.coord, m.sex) = (like.species, beside, like.sex);
    (m.is_peaceful, m.is_fleeing) = (false, true);
    (m.mon.mfleetim, m.level) = (100, 30);
    w.arena.actors[w.player_id].sex = Some(nethacked_arena::ActorSex::Female);
    (w, shk)
}

// GR38-13. C: shk.c shk_move, monmove.c dochug
#[test]
fn a_keeper_who_asks_in_his_move_strikes_again_after_the_answer_only() {
    let (mut asked, mut again) = (0, 0);
    for seed in 0..12 {
        let (mut w, shk) = keeper(M::QUANTUM_MECHANIC, seed);
        grant(&mut w, Prop::TeleportControl);
        let Some(events) = until_asked(&mut w, shk) else {
            continue;
        };
        if asker(&w)["moving"].is_null() {
            continue; // it asked in phase four
        }
        asked += 1;
        assert_eq!(asker(&w)["moving"], "Nothing");
        assert_eq!((wounds(&events, shk).len(), hp(&w)), (0, 900));
        let here = w.hero_coord();
        let told = w.step_player_action(ActionAst::Answer(Reply::Position(here)));
        again += usize::from(wounds(&told, shk).len() > 1 || w.pending_question().is_some());
    }
    assert!(asked > 3 && again > 0, "{asked} {again}");
}

// GR38-13, of a question that is the monster's own. C: mhitu.c doseduce
#[test]
fn a_keeper_who_seduces_in_his_move_keeps_the_rest_of_his_turn() {
    let mut kept = 0;
    for seed in 0..12 {
        let (mut w, shk) = keeper(M::AMOROUS_DEMON, seed);
        w.arena.actors[shk].sex = Some(nethacked_arena::ActorSex::Male);
        let mail = carry_spe(&mut w, K::PLATE_MAIL, Buc::Uncursed, 0);
        w.setworn(Some(mail), WornMask::W_ARM);
        until_asked(&mut w, shk);
        let Some(PendingQuestion::Monster(q)) = &w.pending else {
            continue;
        };
        let frames = serde_json::to_value(q.resume).unwrap();
        kept += u32::from(frames["moving"] == "Nothing");
        for _ in 0..20 {
            if w.pending_question().is_none() {
                break;
            }
            w.step_player_action(ActionAst::Answer(Reply::No));
        }
        assert!(w.pending_question().is_none());
    }
    assert!(kept > 0);
}

fn briefs(events: &[GameEvent]) -> Vec<BriefGlyph> {
    let glyph = |e: &GameEvent| match e {
        GameEvent::BriefDrawn { glyph, .. } => Some(*glyph),
        _ => None,
    };
    events.iter().filter_map(glyph).collect()
}

/// She zaps secret door detection beside a hidden piercer, then breaks an egg on the wall.
fn effects(w: &mut SimulationWorld) -> [Vec<BriefGlyph>; 2] {
    let piercer = walk::spawn(w, M::ROCK_PIERCER, at(HERO.0 - 2, HERO.1));
    w.arena.actors[piercer].mon.mundetected = true;
    let wand = carry_spe(w, K::WAN_SECRET_DOOR_DETECTION, Buc::Uncursed, 5);
    let zap = ActionAst::ZapSelectedWand {
        item_index: index(w, wand) as u32,
        expected_item: Some(wand),
        dir: Direction::East,
        energy: 6,
    };
    let found = briefs(&w.step_player_action(zap));
    w.arena.actors.remove(piercer);
    let egg = carry_spe(w, K::EGG, Buc::Uncursed, 0);
    let throw = ActionAst::Throw {
        item: index(w, egg),
        count: None,
        shotlimit: None,
        dir: Some(Direction::East),
    };
    [found, briefs(&w.step_player_action(throw))]
}

// GR38-14. C: detect.c findone, dothrow.c throwit; display.h mon_to_glyph, obj_to_glyph
#[test]
fn a_brief_effect_shows_what_she_imagines() {
    let egg = K::EGG.obj_index().c_otyp();
    let mut w = walk::room();
    let plain = effects(&mut w);
    assert_eq!(plain[0], [BriefGlyph::Monster(M::ROCK_PIERCER.0)]);
    assert_eq!(plain[1], [BriefGlyph::Object(egg)]);
    let mut w = walk::room();
    w.hero.afflictions.transient.hallucinating = 1000;
    let seen: Vec<_> = (0..5).map(|_| effects(&mut w)).collect();
    let is = |g: &[BriefGlyph], monster| {
        matches!(
            (g, monster),
            ([BriefGlyph::Monster(_)], true) | ([BriefGlyph::Object(_)], false)
        )
    };
    assert!(
        seen.iter().all(|[m, o]| is(m, true) && is(o, false)),
        "{seen:?}"
    );
    for i in 0..2 {
        let others = seen.iter().filter(|s| s[i] != plain[i]).count();
        assert!(others > 2, "{seen:?}");
    }
}

// GR38-15. C: dothrow.c dofire, iactions.c itemactions
#[test]
fn f_of_the_menu_throws_the_aklys_in_her_hand() {
    let mut w = pack_hero::hero();
    let aklys = carry_spe(&mut w, K::AKLYS, Buc::Uncursed, 0);
    let arrows = carry_spe(&mut w, K::ARROW, Buc::Uncursed, 0);
    w.arena.items[arrows].quantity = 9;
    carry_spe(&mut w, K::BOW, Buc::Uncursed, 0);
    w.set_uwep(Some(aklys));
    w.set_uquiver(Some(arrows));
    let (row, before) = (index(&w, arrows), clock(&w));
    act(&mut w, ActionAst::ItemMenu(row));
    let rows = w.pending_question().expect("the menu").rows;
    let fire = rows.iter().position(|r| r.letter == 'f').expect("f");
    act(&mut w, ActionAst::Answer(Reply::Picks(vec![(fire, 0)])));
    let ask = w.pending_question().map(|q| q.text).unwrap_or_default();
    assert!(ask.starts_with("In what direction"), "{ask}");
    assert_eq!((w.uwep(), clock(&w)), (Some(aklys), before));
    act(&mut w, ActionAst::Answer(Reply::Text("l".into())));
    assert_ne!(clock(&w), before);
    assert_eq!(w.arena.items[arrows].quantity, 9);
}

/// `A` puts a charged wand of cancellation into the bag of holding under her: whether it asked
/// about a sale, and what time it took.
fn blows_up(w: &mut SimulationWorld, auto: bool) -> (bool, bool) {
    hearty(w);
    let wand: ItemId = carry_spe(w, K::WAN_CANCELLATION, Buc::Uncursed, 5);
    let here = ItemLocation::Floor(w.hero_coord());
    let bag = pack_hero::new_object(w, K::BAG_OF_HOLDING, here, Buc::Uncursed, 0);
    let before = clock(w);
    act(w, ActionAst::Loot);
    let rows = w.pending_question().expect("the menu").rows;
    let row = rows.iter().position(|r| r.letter == 'i').expect("i");
    act(w, ActionAst::Answer(Reply::Picks(vec![(row, 0)])));
    let rows = w.pending_question().expect("what to put in").rows;
    let row = rows.iter().position(|r| r.item == wand).expect("the wand");
    act(
        w,
        ActionAst::Answer(match auto {
            true => Reply::Auto(vec![row]),
            false => Reply::Picks(vec![(row, 0)]),
        }),
    );
    let sale = matches!(w.pending, Some(PendingQuestion::Sell(_)));
    if sale {
        act(w, ActionAst::Answer(Reply::No));
    }
    assert!(w.pending.is_none() && !w.arena.items.contains_key(bag));
    (sale, clock(w) != before)
}

// GR38-16. C: pickup.c menu_loot, in_container, use_container
#[test]
fn a_bag_that_blows_up_at_the_first_thing_of_all_takes_no_time() {
    for (auto, time) in [(true, false), (false, true)] {
        assert_eq!(blows_up(&mut walk::room(), auto), (false, time));
        assert_eq!(blows_up(&mut store(0).0, auto), (true, time), "in a shop");
    }
}

// GR38-17. C: teleport.c level_tele
#[test]
fn a_debug_hero_goes_to_the_sanctum_before_the_invocation() {
    for (mode, arrives) in [(PlayMode::Debug, true), (PlayMode::Normal, false)] {
        let mut w = pack_hero::hero();
        made::stand_at_invocation(&mut w);
        w.depth -= 2;
        w.plight.uevent.gehennom_entered = true;
        w.play_mode = mode;
        grant(&mut w, Prop::TeleportControl);
        let deep = w.dungeon.topology.sanctum_level;
        let number = w.dungeon.depth(deep);
        let scroll = carry_spe(&mut w, K::SCR_TELEPORTATION, Buc::Cursed, 0);
        let row = index(&w, scroll);
        act(&mut w, ActionAst::Read(row));
        let said = act(&mut w, ActionAst::Answer(Reply::Text(number.to_string())));
        assert_eq!(w.u_uz() == deep, arrives, "{said:?}");
        assert_eq!(said.iter().any(|l| l == "Sorry..."), !arrives, "{said:?}");
    }
}
