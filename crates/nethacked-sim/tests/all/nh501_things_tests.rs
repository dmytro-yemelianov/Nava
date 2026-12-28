//! T1 of M8D: what NetHack 5.0.1 changed in throwing, zapping, wishing and
//! naming, where no trace goes.

use nethacked_arena::{CorpseSpecies, ItemId, ItemLocation};
use nethacked_core::Reply;
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, RoleId};
use nethacked_sim::occupation::Occupation;
use nethacked_sim::{ActionAst, Buc, SimulationWorld};
use nethacked_types::{Alignment, Direction, CORPSTAT_FEMALE, CORPSTAT_MALE};

#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack_hero.rs"]
#[allow(dead_code)]
mod pack_hero;
#[path = "support/walk.rs"]
mod walk;

use pack_hero::{act, carry_spe, index};
use walk::{at, room, spawn};

/// One action with every draw of the generator `raw`.
fn act_raw(w: &mut SimulationWorld, raw: u64, action: ActionAst) -> Vec<String> {
    w.attach_raw(vec![raw; 4096]);
    let said = act(w, action);
    w.attach_raw(Vec::new());
    said
}

fn throw_east(w: &mut SimulationWorld, obj: ItemId, raw: u64) -> Vec<String> {
    let throw = ActionAst::Throw {
        item: index(w, obj),
        count: None,
        shotlimit: None,
        dir: Some(Direction::East),
    };
    act_raw(w, raw, throw)
}

fn zap(w: &mut SimulationWorld, wand: ItemId, dir: Direction, raw: u64) -> Vec<String> {
    let zap = ActionAst::ZapSelectedWand {
        item_index: index(w, wand) as u32,
        expected_item: None,
        dir,
        energy: 0,
    };
    act_raw(w, raw, zap)
}

/// A wielded aklys thrown by a hero who is `blind` or not: what is said, and
/// whether it is still hers.
fn aklys(blind: bool, raw: u64) -> (Vec<String>, bool, u32) {
    let mut w = room();
    let pid = w.player_id;
    let aklys = carry_spe(&mut w, K::AKLYS, Buc::Uncursed, 0);
    w.set_uwep(Some(aklys));
    if blind {
        w.hero.afflictions.transient.blinded = 50;
        w.vision_recalc();
    }
    let hp = w.arena.actors[pid].hp;
    let said = throw_east(&mut w, aklys, raw);
    let lost = hp - w.arena.actors[pid].hp;
    (said, w.invent().contains(&aklys), lost)
}

fn has(said: &[String], line: &str) -> bool {
    said.iter().any(|l| l == line)
}

// C: dothrow.c throwit
#[test]
fn a_tethered_aklys_comes_back_slips_or_hits_the_arm() {
    let (said, hers, lost) = aklys(false, 1);
    assert!(hers && lost == 0, "{said:?}");
    assert!(!said.iter().any(|l| l.contains("tether")), "{said:?}");
    // rn2(100) is not 0, rn2(2) is 0
    let (said, hers, lost) = aklys(true, 2);
    let slips = "Your tethered aklys snaps back but the tether slips from your arm.";
    assert!(has(&said, slips) && hers && lost == 0, "{said:?}");
    // rn2(2) is 1 and rnd(3) is 2; the turn heals one of the three
    let (said, hers, lost) = aklys(true, 1);
    assert!(hers && lost == 2, "{lost}: {said:?}");
    let hit = "Your tethered aklys returns and hits your arm!";
    let at = said.iter().position(|l| l == hit).expect(hit);
    assert_eq!(said[at + 1], "The aklys' tether comes off your arm.");
    // rn2(100) is 0: it stays where it fell, and the tether is told of once
    let (said, hers, _) = aklys(false, 100);
    let off = |l: &&String| *l == "The tether comes off your arm.";
    assert!(!hers && said.iter().filter(off).count() == 1, "{said:?}");
}

// C: dothrow.c thitmonst
#[test]
fn a_knight_who_throws_at_the_sleeping_is_a_caitiff() {
    let mut w = room();
    let pid = w.player_id;
    w.role_id = Some(RoleId::Knight);
    w.arena.actors[pid].alignment = Alignment::Lawful;
    let orc = spawn(&mut w, M::HILL_ORC, at(22, 10));
    w.arena.actors[orc].mon.msleeping = true;
    w.arena.actors[orc].mon.mcanmove = false;
    let dagger = carry_spe(&mut w, K::DAGGER, Buc::Uncursed, 0);
    let said = throw_east(&mut w, dagger, 1);
    assert!(has(&said, "You caitiff!"), "{said:?}");
}

// C: zap.c revive, bhito
#[test]
fn a_hostile_one_that_lives_again_is_not_your_own() {
    let mut w = room();
    let floor = ItemLocation::Floor(at(22, 10));
    let corpse = w.ruleset.create_corpse_record("newt", floor).unwrap();
    w.arena.spawn_item(corpse);
    let wand = carry_spe(&mut w, K::WAN_UNDEAD_TURNING, Buc::Uncursed, 5);
    let said = zap(&mut w, wand, Direction::East, 1);
    let line = said.iter().find(|l| l.contains("newt"));
    let line = line.unwrap_or_else(|| panic!("{said:?}"));
    assert!(line.starts_with("The newt"), "{line}");
}

fn wish(w: &mut SimulationWorld, wand: ItemId, text: &str) -> Vec<String> {
    zap(w, wand, Direction::None, 2);
    act_raw(w, 2, ActionAst::Answer(Reply::Text(text.into())))
}

// C: zap.c makewish, tally_wish
#[test]
fn a_refused_artifact_is_a_wish_that_failed() {
    let mut w = room();
    let wand = carry_spe(&mut w, K::WAN_WISHING, Buc::Uncursed, 9);
    // rn2(nartifacts()) of the generator's 2: 0, 0 and 2, more than 1
    wish(&mut w, wand, "Grayswandir");
    wish(&mut w, wand, "Stormbringer");
    let before = (w.conducts.wishes, w.conducts.wisharti);
    assert_eq!((before, w.conducts.failed_wishes), ((2, 2), 0));
    let said = wish(&mut w, wand, "Vorpal Blade");
    assert!(said.iter().any(|l| l.contains("disappear")), "{said:?}");
    let c = &w.conducts;
    assert_eq!((c.wishes, c.wisharti, c.failed_wishes), (3, 3, 1));
    let told: Vec<_> = w
        .progress
        .history
        .chronicle
        .iter()
        .map(|l| &l.text)
        .collect();
    let last = &told[told.len() - 2..];
    assert_eq!(*last[0], "made an artifact wish - \"Vorpal Blade\"");
    assert_eq!(*last[1], "wish failed for \"Vorpal Blade\"");
}

/// A corpse of `species` and of the sex `spe`, with the letter `invlet`.
fn corpse(w: &mut SimulationWorld, species: M, spe: i8, invlet: char) -> ItemId {
    let id = carry_spe(w, K::CORPSE, Buc::Uncursed, spe);
    let item = &mut w.arena.items[id];
    item.corpse_species = Some(CorpseSpecies::Vanilla(species.c_name().into()));
    item.obj.invlet = invlet;
    id
}

// C: invent.c check_for_puzzling_nonmerge; objnam.c doname_base
#[test]
fn corpses_that_differ_in_sex_alone_tell_it_in_a_list() {
    let mut w = room();
    let he = corpse(&mut w, M::NEWT, CORPSTAT_MALE, 'a');
    let she = corpse(&mut w, M::NEWT, CORPSTAT_FEMALE, 'b');
    let other = corpse(&mut w, M::JACKAL, CORPSTAT_MALE, 'c');
    let chain = [he, she, other];
    let names = |w: &mut SimulationWorld| chain.map(|id| w.doname_observe(id));
    assert_eq!(
        names(&mut w),
        ["a newt corpse", "a newt corpse", "a jackal corpse"]
    );
    let told = w.telling_sexes(&chain, names);
    let both = ["a male newt corpse", "a female newt corpse"];
    assert_eq!(told, [both[0], both[1], "a jackal corpse"]);
    assert_eq!(names(&mut w)[0], "a newt corpse");
    // C looks at the letters: goods on the floor that had none do not puzzle
    w.arena.items[she].obj.invlet = '\0';
    assert_eq!(w.telling_sexes(&chain, names)[0], "a newt corpse");
}

// C: spell.c learn
#[test]
fn a_book_that_went_blank_is_not_learned() {
    let mut w = room();
    let book = carry_spe(&mut w, K::SPE_BLANK_PAPER, Buc::Uncursed, 0);
    w.spells.spbook.book = Some(book);
    w.spells.spbook.delay = -1;
    w.moveloop.occupation = Some(Occupation::Studying);
    act(&mut w, ActionAst::Wait);
    assert_eq!(w.spells.spbook.delay, 0);
    assert!(w.moveloop.occupation.is_none() && w.spells.spl_book.is_empty());
}
