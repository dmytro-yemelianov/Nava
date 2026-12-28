//! The bones a dead hero leaves: C bones.c `can_make_bones`, `drop_upon_death`, `savebones`.

use nethacked_arena::ItemLocation;
use nethacked_data::{create_item_record, ItemKindId as K, MonsterSpeciesId as M, WornMask};
use nethacked_sim::bones::BonesBody;
use nethacked_sim::{EndHow, GameEvent, Killer, SimulationWorld};
use nethacked_types::{Buc, Locale};
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;

/// The hero on a level that bones may be left on.
fn deep(seed: u64) -> SimulationWorld {
    let mut w = one_hero::new(seed);
    w.set_locale(Locale::En);
    w.depth = 9;
    w.player_gold = 77;
    w
}

/// The first of the games that end in `how` to leave bones, and those bones.
fn bones(how: EndHow, set: impl Fn(&mut SimulationWorld)) -> (SimulationWorld, BonesBody) {
    for seed in 0..60 {
        let mut w = deep(seed);
        set(&mut w);
        let events = w.end_game(how, Killer::by("starvation"));
        let made = |e: &GameEvent| matches!(e, GameEvent::BonesMade { .. });
        if events.iter().any(made) {
            let id = w.bonesid(w.u_uz());
            let body = w.open_bones(&id, &mut Vec::new());
            let body = body.expect("this level's").expect("whole");
            return (w, body);
        }
    }
    panic!("no bones in 60 games");
}

fn ghost(body: &BonesBody) -> Option<&nethacked_arena::ActorRecord> {
    let of = |m: &nethacked_arena::ActorRecord| m.mon.ebones.is_some();
    (body.level.monsters.iter().map(|(_, m)| m)).find(|m| of(m))
}

// C: bones.c savebones, drop_upon_death, resetobjs: her ghost, her gold, the things she had,
// and the cemetery
#[test]
fn a_dead_hero_leaves_a_ghost_her_things_and_a_record() {
    let (w, body) = bones(EndHow::Starving, |_| {});
    let ghost = ghost(&body).expect("a ghost");
    assert!(w
        .ruleset
        .monsters
        .iter()
        .any(|d| d.id == Some(M::GHOST) && ghost.name == d.name));
    let hers = w.arena.actors[w.player_id].name.clone();
    assert_eq!(ghost.mon.mgivenname.as_deref(), Some(hers.as_str()));
    let gold: u32 = body
        .level
        .items
        .iter()
        .filter(|(_, i)| i.name == "gold piece")
        .map(|(_, i)| i.quantity)
        .sum();
    assert!(gold >= 77, "{gold}");
    let carried =
        |i: &nethacked_arena::ItemRecord| i.location == ItemLocation::CarriedBy(w.player_id);
    assert!(!body
        .level
        .items
        .iter()
        .any(|(_, i)| carried(i) || i.obj.invlet != '\0'));
    let cursed = body
        .level
        .items
        .iter()
        .filter(|(_, i)| i.buc == Buc::Cursed)
        .count();
    assert!(cursed > 0);
    let dead = &body.level.level.bonesinfo[0];
    assert!(dead.who.starts_with(&format!("{hers}-")), "{}", dead.who);
    assert!(dead.how.contains("starv"), "{}", dead.how);
    assert!(body.level.level.memory.is_empty());
}

// C: bones.c savebones: a statue holds her things
#[test]
fn who_turns_to_stone_leaves_a_statue_with_her_things() {
    let (w, body) = bones(EndHow::Stoning, |_| {});
    let named = Some(w.arena.actors[w.player_id].name.as_str());
    let hers =
        |i: &nethacked_arena::ItemRecord| i.name == "statue" && i.obj.oname.as_deref() == named;
    let statue = body.level.items.iter().find(|(_, i)| hers(i));
    let (statue, _) = statue.expect("her statue");
    let inside = |i: &nethacked_arena::ItemRecord| i.location == ItemLocation::InContainer(*statue);
    assert!(body.level.items.iter().any(|(_, i)| inside(i)));
}

// C: bones.c can_make_bones, no_bones_level; the option
#[test]
fn no_bones_near_the_top_without_the_option_or_in_the_discover_mode() {
    let none = |set: fn(&mut SimulationWorld)| {
        (0..20).all(|seed| {
            let mut w = deep(seed);
            set(&mut w);
            let events = w.end_game(EndHow::Died, Killer::by("starvation"));
            !events
                .iter()
                .any(|e| matches!(e, GameEvent::BonesMade { .. }))
        })
    };
    assert!(none(|w| w.depth = 1));
    assert!(none(|w| w.options.bones = false));
    assert!(none(|w| w.plight.uswallow = true));
    assert!(!none(|_| {}));
}

// GR38-6. C: bones.c drop_upon_death, light.c obj_is_burning
#[test]
fn worn_gold_dragon_scales_shine_no_more_in_the_bones() {
    for how in [EndHow::Starving, EndHow::Stoning] {
        let (_, body) = bones(how, |w| {
            for worn in w.invent() {
                w.setnotworn(worn);
            }
            let hers = ItemLocation::CarriedBy(w.player_id);
            let mail = create_item_record(K::GOLD_DRAGON_SCALE_MAIL, hers, Buc::Uncursed);
            let mail = w.arena.spawn_item(mail);
            w.arena.items[mail].obj.lamplit = true;
            w.setworn(Some(mail), WornMask::W_ARM);
        });
        let mail = |i: &&nethacked_arena::ItemRecord| i.name == "gold dragon scale mail";
        let mail = body.level.items.iter().map(|(_, i)| i).find(mail);
        assert!(!mail.expect("her mail").obj.lamplit, "{how:?}");
    }
}

// GR38-18. C: end.c really_done, which notes the Amulet once the bones have taken it
#[test]
fn the_record_has_no_amulet_that_lies_in_the_bones() {
    let (w, body) = bones(EndHow::Starving, |w| {
        let hers = ItemLocation::CarriedBy(w.player_id);
        let amulet = create_item_record(K::AMULET_OF_YENDOR, hers, Buc::Uncursed);
        w.arena.spawn_item(amulet);
    });
    // resetobjs leaves a cheap plastic imitation of it
    let name = &w.ruleset.item_by_id(K::FAKE_AMULET_OF_YENDOR).unwrap().name;
    assert!(body.level.items.iter().any(|(_, i)| i.name == *name));
    let line = &w.game_end().expect("ended").record_line;
    assert!(line.ends_with("starvation\n"), "{line}");
}

#[test]
fn a_name_in_cyrillic_stays_with_the_ghost() {
    let name = "Мар_яна_Ґудзь";
    let (_, body) = bones(EndHow::Died, |w| {
        let hero = w.player_id;
        w.arena.actors.get_mut(hero).unwrap().name = name.into();
    });
    let ghost = ghost(&body).expect("a ghost");
    assert_eq!(ghost.mon.mgivenname.as_deref(), Some(name));
}
