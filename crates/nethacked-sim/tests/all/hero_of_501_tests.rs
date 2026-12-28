//! What NetHack 5.0.1 changed around the hero: the town's buildings, those who say
//! nothing, the names of levels in wizard mode, and the spikes under a rider.

use nethacked_core::Reply;
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, WornMask};
use nethacked_dungeon::room::{Rect, Room, RoomType};
use nethacked_i18n::{LoreLine, Telling};
use nethacked_sim::options::PlayMode;
use nethacked_sim::{ActionAst, Buc};
use nethacked_types::{BranchId, Direction, Locale, MountState, TrapType};

use crate::y1_form_tests::pack_hero::{act, carry_spe, hero, index, lines};
use walk::{at, spawn};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;

// C: hack.c in_town
#[test]
fn the_buildings_of_a_town_are_in_it() {
    let mut w = hero();
    w.level.flags.has_town = true;
    assert!(
        w.in_town(at(40, 15)),
        "no room has rooms: all of it is town"
    );
    let mut town = Room::new(Rect::new(8, 3, 5, 5), RoomType::Normal);
    (town.nsubrooms, town.irregular) = (1, true);
    let walls = (town.rect.x1, town.rect.x2);
    w.level.rooms = vec![town];
    assert!(w.in_town(at(walls.0, 5)) && w.in_town(at(walls.1, 5)));
    assert!(!w.in_town(at(walls.1 + 1, 5)));
}

// C: sounds.c domonnoise, walltalkmsg
#[test]
fn a_silent_monster_is_said_to_be_so() {
    let mut w = hero();
    let lichen = spawn(&mut w, M::LICHEN, at(11, 5));
    let mut events = Vec::new();
    assert!(!w.domonnoise(lichen, &mut events), "it takes no time");
    assert_eq!(lines(&events), ["The lichen makes no sound."]);
}

// C: teleport.c domagicportal
#[test]
fn a_portal_to_nowhere_makes_her_nostalgic() {
    let mut w = hero();
    w.maketrap(at(11, 5), TrapType::MagicPortal, &mut Vec::new());
    let told = act(&mut w, ActionAst::Move(Direction::East));
    let line = "You feel nostalgic for the Great Smoky Mountains.";
    assert!(told.iter().any(|l| l == line), "{told:?}");
}

// C: teleport.c level_tele, dungeon.c find_level_substr
#[test]
fn a_wizard_names_the_level_she_teleports_to() {
    let mut w = hero();
    w.play_mode = PlayMode::Debug;
    let scroll = carry_spe(&mut w, K::SCR_TELEPORTATION, Buc::Cursed, 0);
    let item = index(&w, scroll);
    act(&mut w, ActionAst::Read(item));
    act(&mut w, ActionAst::Answer(Reply::Text("strt".into())));
    assert_eq!((w.current_branch, w.depth), (BranchId::Quest, 1));
}

/// The iron shoes are hers, not her pony's.
// C: trap.c trapeffect_pit
#[test]
fn her_iron_shoes_do_not_keep_her_steed_off_the_spikes() {
    for rides in [false, true] {
        let mut w = hero();
        let shoes = carry_spe(&mut w, K::IRON_SHOES, Buc::Uncursed, 0);
        w.setworn(Some(shoes), WornMask::W_ARMF);
        if rides {
            let steed_id = spawn(&mut w, M::PONY, at(10, 5));
            w.hero.mount = Some(MountState { steed_id });
        }
        w.maketrap(at(11, 5), TrapType::SpikedPit, &mut Vec::new());
        let told = act(&mut w, ActionAst::Move(Direction::East));
        let spiked = told.iter().any(|l| l.contains("set of sharp iron spikes"));
        assert_eq!(spiked, rides, "{told:?}");
    }
}

// C: detect.c do_mapping, map_monst's 'I'
#[test]
fn a_map_forgets_the_unseen_monster_that_is_not_there() {
    let mut w = hero();
    let there = spawn(&mut w, M::STALKER, at(8, 7));
    for c in [at(8, 3), at(8, 7)] {
        w.level.remembered_unseen.insert(c);
    }
    let scroll = carry_spe(&mut w, K::SCR_MAGIC_MAPPING, Buc::Uncursed, 0);
    let item = index(&w, scroll);
    w.arena.actors[there].mon.minvis = true;
    w.arena.actors[there].mon.mcanmove = false;
    act(&mut w, ActionAst::Read(item));
    assert!(!w.level.remembered_unseen.contains(&at(8, 3)));
    assert!(w.level.remembered_unseen.contains(&at(8, 7)));
}

// C: rumors.c outrumor
#[test]
fn the_oracle_signs_to_the_deaf() {
    let how = Telling::Plainly;
    let told = |deaf| LoreLine::TrueToHerWord { how, deaf }.text(Locale::En);
    assert!(told(true).ends_with("signs: "), "{}", told(true));
    assert!(told(false).ends_with("says: "));
}
