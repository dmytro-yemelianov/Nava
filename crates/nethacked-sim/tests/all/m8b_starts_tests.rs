//! The challenges and names chosen for a new game, and its first lines (M8b W2).

use nethacked_core::Reply;
use nethacked_data::ruleset::{Ruleset, RulesetRef};
use nethacked_data::{CharacterConfig, ItemKindId as K, PetType, RoleId};
use nethacked_replay::{self as oracle, Draw};
use nethacked_sim::question::QuestionKind;
use nethacked_sim::world::Stream;
use nethacked_sim::{ActionAst, GameEvent, SimulationWorld};
use nethacked_types::{Alignment, Skill, SkillLevel};
use serde_json::Value;

use crate::m7b_new_game_tests::{config_of, hero_at, numbers, step_draws};

/// A new game of `config` with the `options` of C's config.
fn started(options: &str, config: CharacterConfig) -> SimulationWorld {
    let mut stream = Stream::from(1);
    let set = stream.start.set(options);
    assert!(set.accepted, "{options}: {:?}", set.messages);
    let rules = (Ruleset::vanilla(), RulesetRef::vanilla());
    SimulationWorld::new_with_character_and_ruleset(stream, config, rules.0, rules.1)
}

fn a(role: RoleId, pettype: PetType) -> CharacterConfig {
    let alignment = match role {
        RoleId::Knight => Alignment::Lawful,
        _ => Alignment::Neutral,
    };
    CharacterConfig {
        role,
        alignment,
        pettype,
        ..CharacterConfig::default()
    }
}

/// The type, number and enchantment of each thing she carries.
fn pack(w: &SimulationWorld) -> Vec<[i64; 3]> {
    let of = |id| {
        let item = &w.arena.items[id];
        let otyp = w.obj_idx(id).expect("a type").c_otyp();
        [otyp.into(), item.quantity.into(), item.enchantment.into()]
    };
    w.invent().into_iter().map(of).collect()
}

fn answer(w: &mut SimulationWorld, reply: Reply) -> Vec<GameEvent> {
    w.step_player_action(ActionAst::Answer(reply))
}

/// The kit and the skills of a recorded start, made again from C's draws.
// C: u_init.c ini_inv, u_init_skills_discoveries, pauper_reinit
#[test]
fn the_kit_of_a_nudist_and_of_a_pauper_is_cs() {
    for (scene, options) in [
        ("w2-start-nudist", "nudist"),
        ("w2-start-pauper", "pauper"),
        ("w2-start-pauper-wizard", "pauper"),
        ("w2-start-pauper-knight", "pauper"),
    ] {
        let t = oracle::load(scene);
        let mut w = started(options, config_of(&t));
        let draws: Vec<Draw> = step_draws(&t, "u_init_inventory_attrs");
        w.attach_tape(draws);
        w.u_init_inventory_attrs();
        assert_eq!(w.tape_left(), 0, "{scene}: C draws Rust did not make");
        w.u_init_skills_discoveries();
        let c = hero_at(&t, "newgame_end");
        if options == "nudist" {
            let theirs: Vec<Value> = numbers(&c, "pack");
            let field = |o: &Value, name: &str| o[name].as_i64().unwrap();
            let theirs = theirs.iter();
            let theirs = theirs.map(|o| ["otyp", "quan", "spe"].map(|name| field(o, name)));
            assert_eq!(pack(&w), theirs.collect::<Vec<_>>(), "{scene}");
        } else {
            assert_eq!(pack(&w), [] as [[i64; 3]; 0], "{scene}");
            assert_eq!(w.hero.skills.available_slots, 2, "{scene}");
        }
        let mut skills = Skill::ALL.into_iter();
        let learned = |s| w.hero.skills.level(s) > SkillLevel::Unskilled;
        assert_eq!(skills.any(learned), options == "nudist", "{scene}");
    }
}

// C: u_init.c knows_object, knows_class, pauper_reinit
#[test]
fn a_pauper_recognizes_one_object_and_knows_no_spell() {
    let known = |w: &SimulationWorld, kind| w.oc_name_known(kind);
    let w = started("pauper", a(RoleId::Wizard, PetType::None));
    assert!(known(&w, K::SPE_FORCE_BOLT) && !known(&w, K::SPE_SLEEP));
    assert!(w.spell_rows().is_empty());
    let w = started("pauper", a(RoleId::Valkyrie, PetType::None));
    assert!(!known(&w, K::DWARVISH_IRON_HELM));
    let w = started("nudist", a(RoleId::Valkyrie, PetType::None));
    assert!(known(&w, K::DWARVISH_IRON_HELM));
}

// C: u_init.c u_init_misc; youprop.h PermaBlind, Deaf
#[test]
fn blindness_and_deafness_from_birth_last() {
    let mut w = started("blind,deaf", a(RoleId::Valkyrie, PetType::None));
    assert!(w.blind() && w.deaf());
    w.make_blinded(3, false, &mut Vec::new());
    w.make_blinded(0, false, &mut Vec::new());
    assert!(w.blind(), "a cure is for blindness that passes");
    let w = started("noblind", a(RoleId::Valkyrie, PetType::None));
    assert!(!w.blind() && !w.deaf());
}

// C: dog.c makedog
#[test]
fn the_pet_has_the_name_of_its_kind_and_a_paupers_pony_no_saddle() {
    let names = "catname:Tama,dogname:Rex,horsename:Rocinante";
    for (options, role, pet, name, saddled) in [
        (names, RoleId::Valkyrie, PetType::Cat, "Tama", false),
        (names, RoleId::Samurai, PetType::Dog, "Rex", false),
        ("noblind", RoleId::Samurai, PetType::Dog, "Hachi", false),
        (names, RoleId::Knight, PetType::Horse, "Rocinante", true),
        ("pauper", RoleId::Knight, PetType::Horse, "", false),
    ] {
        let w = started(options, a(role, pet));
        let mut pets = w.arena.actors.iter().filter(|(_, m)| m.is_tame);
        let (id, pet) = pets.next().expect("her pet");
        assert_eq!(
            pet.mon.mgivenname.as_deref().unwrap_or(""),
            name,
            "{options}"
        );
        let things = w.arena.items_carried_by(id);
        let saddle = things
            .into_iter()
            .any(|i| w.arena.items[i].name == "saddle");
        assert_eq!(saddle, saddled, "{options} {role:?}");
    }
}

// C: invent.c reroll_menu; allmain.c newgame
#[test]
fn a_hero_is_made_again_until_she_is_kept() {
    let mut w = started("reroll", a(RoleId::Valkyrie, PetType::None));
    let mut before = Vec::new();
    for again in 1..=3 {
        let q = w.pending_question().expect("the menu");
        assert_eq!(
            (q.kind, q.text.as_str()),
            (QuestionKind::Menu, "Reroll this character?")
        );
        assert_eq!(q.rows.iter().map(|r| r.letter).collect::<String>(), "pr");
        let last = q.heads.last().unwrap().1.clone();
        assert!(last.starts_with("St:"), "{last}");
        before.push(last);
        assert!(w.welcome(true).is_empty(), "no greeting yet");
        answer(&mut w, Reply::Picks(vec![(1, 1)]));
        assert_eq!(w.progress.history.roleplay.numrerolls, again);
    }
    before.dedup();
    assert!(before.len() > 1, "{before:?}");
    // a menu closed without a pick asks again
    answer(&mut w, Reply::Quit);
    assert_eq!(w.pending_question().unwrap().kind, QuestionKind::YesNo);
    let greeting = format!("{:?}", answer(&mut w, Reply::No));
    assert!(greeting.contains("welcome to NetHack!"), "{greeting}");
    assert!(w.pending_question().is_none());
    assert!(!w.hero.skills.skills.is_empty());
}

// C: allmain.c newgame, com_pager
#[test]
fn the_legend_is_told_when_it_is_set() {
    let page = |options| {
        let w = started(options, a(RoleId::Valkyrie, PetType::None));
        let events = w.welcome(true);
        events.into_iter().find_map(|e| match e {
            GameEvent::Page { lines, .. } => Some(lines.join("\n")),
            _ => None,
        })
    };
    let told = page("legacy").expect("the legend");
    assert!(
        told.starts_with("It is written in the Book of Odin:"),
        "{told}"
    );
    let poor = page("legacy,pauper").expect("a pauper's legend");
    assert_ne!(poor, told);
    // on by default, as in C
    assert_eq!(page("noblind"), Some(told));
    assert_eq!(page("!legacy"), None);
}

/// What each role recognizes at the start, by types that no kit holds.
// C: u_init.c u_init_role, knows_class, knows_object
#[test]
fn each_role_knows_the_types_of_its_case() {
    use RoleId::*;
    let all_weapons = [Barbarian, Knight, Valkyrie, Samurai];
    let with_launchers = [Barbarian, Knight, Valkyrie, Samurai, Ranger];
    let armor = [Barbarian, Knight, Valkyrie, Samurai, Monk];
    let table: [(K, &[RoleId]); 8] = [
        (K::AKLYS, &all_weapons),
        (K::HALBERD, &[Knight, Samurai]),
        (K::YA, &with_launchers),
        (K::IRON_SHOES, &armor),
        (K::SACK, &[Archaeologist, Rogue]),
        (K::TOUCHSTONE, &[Archaeologist]),
        (K::POT_FULL_HEALING, &[Healer]),
        (K::WOODEN_HARP, &[Samurai]), // "koto"
    ];
    let roles = [
        Archaeologist,
        Barbarian,
        Caveman,
        Healer,
        Knight,
        Monk,
        Priest,
        Rogue,
        Ranger,
        Samurai,
        Tourist,
        Valkyrie,
        Wizard,
    ];
    for role in roles {
        let alignment = match role {
            Knight | Samurai | Archaeologist => Alignment::Lawful,
            Rogue => Alignment::Chaotic,
            _ => Alignment::Neutral,
        };
        let w = started(
            "noblind",
            CharacterConfig {
                alignment,
                ..a(role, PetType::None)
            },
        );
        for (kind, who) in &table {
            assert_eq!(
                w.oc_name_known(*kind),
                who.contains(&role),
                "{role:?} {kind:?}"
            );
        }
    }
}
