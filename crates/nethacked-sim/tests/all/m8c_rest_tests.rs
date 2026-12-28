//! M8c R1: the questions, menus and looks that the commands of the milestones before left out.

use nethacked_arena::{DLevel, ItemLocation};
use nethacked_core::engraving::{Engraving, EngravingMedium};
use nethacked_core::Reply;
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, Prop, WornMask};
use nethacked_sim::options::PlayMode;
use nethacked_sim::{ActionAst, Buc, Coord, Gloc, SimulationWorld, Within};
use nethacked_types::Tile;

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;

use crate::y1_form_tests::pack_hero;
use pack_hero::{act, carry_spe, hero, index, lines};

const HERE: Coord = Coord::new_unchecked(10, 5);

fn answer(w: &mut SimulationWorld, reply: Reply) -> Vec<String> {
    act(w, ActionAst::Answer(reply))
}

fn asked(w: &SimulationWorld) -> String {
    w.pending_question().map(|q| q.text).unwrap_or_default()
}

/// Picks the row whose text has `word`.
fn take(w: &mut SimulationWorld, word: &str) -> Vec<String> {
    let rows = w.pending_question().expect("a menu").rows;
    let row = rows.iter().position(|r| r.text.contains(word));
    let row = row.unwrap_or_else(|| panic!("{word}: {rows:?}"));
    answer(w, Reply::Picks(vec![(row, 0)]))
}

fn time(w: &SimulationWorld) -> (u64, u32) {
    (w.scheduler.turn, w.scheduler.hero_energy)
}

fn blinded(w: &mut SimulationWorld) {
    w.hero_props.get_mut(Prop::Blinded).intrinsic = 50;
}

// C: do.c dodown
#[test]
fn the_gate_to_gehennom_asks_until_she_has_entered() {
    let mut w = hero();
    w.level.set_tile(HERE, Tile::Stairs { up: false });
    let below = DLevel {
        dlevel: w.u_uz().dlevel + 1,
        ..w.u_uz()
    };
    w.stairway_add(HERE, false, false, below);
    w.dungeon.topology.valley_level = w.u_uz();
    let (from, before) = (w.u_uz(), time(&w));
    let said = act(&mut w, ActionAst::Descend);
    let gate = "You are standing at the gate to Gehennom.";
    let cruelty = "Unspeakable cruelty and harm lurk down there.";
    assert_eq!(said, [gate, cruelty]);
    assert_eq!(asked(&w), "Are you sure you want to enter?");
    answer(&mut w, Reply::No);
    assert_eq!((w.u_uz(), time(&w)), (from, before));
    assert!(!w.plight.uevent.gehennom_entered);
    act(&mut w, ActionAst::Descend);
    let said = answer(&mut w, Reply::Yes);
    assert_eq!(said.first().map(String::as_str), Some("So be it."));
    assert!(w.plight.uevent.gehennom_entered && w.u_uz() != from);
}

// C: do_wear.c accessory_or_armor_on
#[test]
fn a_helm_of_opposite_alignment_is_refused_in_the_quest() {
    let mut w = hero();
    let helm = carry_spe(&mut w, K::HELM_OF_OPPOSITE_ALIGNMENT, Buc::Uncursed, 0);
    w.dungeon.topology.qstart_level = w.u_uz();
    w.divine_protection = 3;
    let faith = w.gods.ualignbase;
    let row = index(&w, helm);
    let said = act(&mut w, ActionAst::Wear(row));
    assert!(!said.is_empty());
    assert_eq!(w.divine_protection, 0);
    assert_eq!(w.gods.ualignbase, faith);
    assert_eq!(w.arena.items[helm].obj.owornmask, 0);
}

// C: getpos.c gather_locs
#[test]
fn the_cursor_finds_doors_objects_and_monsters_the_nearest_first() {
    let mut w = walk::room();
    let hero = w.hero_coord();
    let [near, far] = [walk::at(22, 10), walk::at(26, 12)];
    walk::drop_at(&mut w, far, K::DAGGER);
    walk::drop_at(&mut w, near, K::DAGGER);
    walk::spawn(&mut w, M::JACKAL, walk::at(18, 9));
    w.update_memory();
    assert_eq!(w.gather_locs(Gloc::Objs, Within::All), [hero, near, far]);
    assert_eq!(
        w.gather_locs(Gloc::Mons, Within::All),
        [hero, walk::at(18, 9)]
    );
    assert_eq!(w.gather_locs(Gloc::Door, Within::All), [hero]);
    assert_eq!(w.getpos_marked(), None, "nothing is asked");
}

// C: invent.c doorganize_core, display_used_invlets
#[test]
fn the_slot_is_asked_five_times_and_shows_the_letters_in_use() {
    let mut w = hero();
    let dagger = carry_spe(&mut w, K::DAGGER, Buc::Uncursed, 0);
    let slot = |w: &SimulationWorld| w.arena.items[dagger].obj.invlet;
    let old = slot(&w);
    let row = index(&w, dagger);
    act(&mut w, ActionAst::ItemMenu(row));
    take(&mut w, "Adjust");
    answer(&mut w, Reply::Text("?".into()));
    assert_eq!(asked(&w), "Inventory letters used:");
    answer(&mut w, Reply::Picks(Vec::new()));
    for _ in 2..5 {
        let said = answer(&mut w, Reply::Text("!".into()));
        assert_eq!(said, ["Select an inventory slot letter."]);
    }
    let said = answer(&mut w, Reply::Text("!".into()));
    assert_eq!(said, ["Never mind."]);
    assert!(w.pending_question().is_none());
    assert_eq!(slot(&w), old);
}

/// Her at the question for a level in the debug mode, with the menu open.
fn at_the_level_menu() -> SimulationWorld {
    let mut w = hero();
    w.play_mode = PlayMode::Debug;
    w.hero_props.get_mut(Prop::TeleportControl).extrinsic = WornMask::W_RINGL.bits();
    let scroll = carry_spe(&mut w, K::SCR_TELEPORTATION, Buc::Cursed, 0);
    let row = index(&w, scroll);
    act(&mut w, ActionAst::Read(row));
    assert!(asked(&w).starts_with("To what level"), "{}", asked(&w));
    answer(&mut w, Reply::Text("?".into()));
    w
}

// C: teleport.c level_tele, dungeon.c print_dungeon
#[test]
fn a_question_mark_shows_the_levels_to_go_to() {
    let mut w = at_the_level_menu();
    let menu = w.pending_question().expect("the menu");
    assert_eq!(menu.rows[0].letter, 'a');
    assert!(!menu.heads.is_empty(), "the dungeons");
    let from = w.u_uz();
    let mut left = w.clone();
    answer(&mut left, Reply::Quit);
    assert_eq!(left.u_uz(), from);
    take(&mut w, "medusa");
    assert_eq!(w.u_uz(), w.dungeon.topology.medusa_level);
}

// C: teleport.c level_tele ("Endgame prerequisite:")
#[test]
fn the_endgame_gives_her_the_amulet_first() {
    let mut w = at_the_level_menu();
    let said = take(&mut w, "astral");
    let amulet = |l: &String| l.starts_with("Endgame prerequisite:");
    assert!(said.iter().any(amulet), "{said:?}");
}

// C: options.c handler_autopickup_exception
#[test]
fn the_exceptions_of_autopickup_have_their_menus() {
    let mut w = hero();
    let held = |w: &SimulationWorld| -> Vec<(bool, String)> {
        let all = w.options.autopickup_exceptions.iter();
        all.map(|e| (e.grab, e.pattern.clone())).collect()
    };
    w.ask_options(&[], false);
    take(&mut w, "autopickup exceptions");
    assert_eq!(w.pending_question().unwrap().rows.len(), 2, "add and exit");
    for pattern in ["<dagger", ">.*corpse"] {
        take(&mut w, "add new");
        answer(&mut w, Reply::Text(pattern.into()));
    }
    let both = [(false, ".*corpse".to_string()), (true, "dagger".into())];
    assert_eq!(held(&w), both);
    take(&mut w, "list autopickup");
    let heads = w.pending_question().unwrap().heads;
    assert!(heads.iter().any(|(_, h)| h == "\"<dagger\""), "{heads:?}");
    answer(&mut w, Reply::Picks(Vec::new()));
    take(&mut w, "remove existing");
    take(&mut w, "corpse");
    assert_eq!(held(&w), both[1..]);
    assert_eq!(asked(&w), "Do what?");
}

// C: invent.c dolook, look_here
#[test]
fn a_blind_look_takes_a_move_only_if_she_can_reach_the_floor() {
    for (blind, floats, takes) in [
        (false, false, false),
        (true, false, true),
        (true, true, false),
    ] {
        let mut w = hero();
        if blind {
            blinded(&mut w);
        }
        if floats {
            w.hero_props.get_mut(Prop::Levitation).intrinsic = 50;
        }
        let before = time(&w);
        act(&mut w, ActionAst::LookHere);
        assert_eq!(time(&w) != before, takes, "{blind} {floats}");
    }
}

// C: engrave.c wipe_engr_at, read_engr_at
#[test]
fn a_worn_mark_does_not_end_the_sentence_but_the_original_does() {
    let read = |text: &str, pristine: &str, off: usize| {
        let mut w = hero();
        let mut engr = Engraving::new(text, EngravingMedium::Dust);
        engr.pristine_text = pristine.into();
        engr.off = off;
        w.level.engravings.insert(HERE, engr);
        let mut events = Vec::new();
        w.read_engr_at(HERE, &mut events);
        assert_eq!(w.level.engravings[&HERE].remembered_text, text);
        lines(&events).pop()
    };
    let line = |s: &str| Some(s.to_string());
    assert_eq!(read("Go!", "Go!", 0), line("You read: \"Go!\""));
    assert_eq!(read("Go!", "Gol", 0), line("You read: \"Go!\"."));
    assert_eq!(read("o!", "Go!", 1), line("You read: \"o!\""));
}

// C: pickup.c doloot_core
#[test]
fn a_locked_box_does_not_keep_her_from_the_next() {
    let mut w = walk::room();
    let here = w.hero_coord();
    for (kind, locked) in [(K::SACK, false), (K::CHEST, true)] {
        let id = walk::drop_at(&mut w, here, kind);
        w.arena.items[id].locked = locked;
        let apple = walk::drop_at(&mut w, here, K::APPLE);
        w.arena.items[apple].location = ItemLocation::InContainer(id);
    }
    act(&mut w, ActionAst::Loot);
    let rows = w.pending_question().expect("which?").rows.len();
    let said = answer(&mut w, Reply::Picks((0..rows).map(|r| (r, 0)).collect()));
    assert!(said.iter().any(|l| l.contains("locked")), "{said:?}");
    let sack = w.looted().map(|id| w.arena.items[id].name.clone());
    assert_eq!(sack.as_deref(), Some("sack"));
}
