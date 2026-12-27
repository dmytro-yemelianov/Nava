//! The record against C topten.c: its names on statues, and what `-s` prints.

use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M};
use nethacked_types::Locale;

use super::{parse_record, prscore};
use crate::mkobj::CorpstatFlags;
use crate::oracle::Draw;
use crate::world::SimulationWorld;

const RECORD: &str = "\
5.0.0 9000 0 3 3 0 16 1 20260101 20250101 1000 Wiz Hum Mal Neu Hero0,killed by a newt
5.0.0 8900 0 3 3 0 16 1 20260101 20250101 1001 Sam Hum Fem Neu Hero1,killed by a newt
4.0.0 8800 0 3 3 0 16 1 20260101 20250101 0 Pri Elf Mal Neu Hero2,killed by a newt
";

/// A statue made with the record `record`, by exactly these draws.
fn statue(record: &str, player: M, draws: &[(&str, i64, i64)]) -> (bool, i8, Option<String>) {
    let mut w = SimulationWorld::new_with_seed(1);
    w.set_scores(parse_record(record));
    let obj = w.mksobj(K::STATUE, false, false);
    let at = w.hero_coord();
    w.place_object(obj, at);
    let draw = |&(func, arg, result): &(&str, i64, i64)| Draw {
        func: func.into(),
        args: vec![arg],
        result,
        site: "test topten.c:0".into(),
    };
    w.attach_tape(draws.iter().map(draw).collect());
    if !w.tt_oname(obj) {
        assert_eq!(w.tape_left(), 0);
        return (false, 0, None);
    }
    assert_eq!(w.tape_left(), 0);
    let it = &w.arena.items[obj];
    let of_player = w.corpsenm(obj) == w.species_index(player);
    (of_player, it.enchantment, w.oname_of(it))
}

// C: topten.c get_rnd_toptenentry, tt_oname, classmon
#[test]
fn a_statue_has_the_name_the_role_and_the_sex_of_an_entry() {
    let hero = |n: i32| Some(format!("Hero{n}"));
    let second = statue(RECORD, M::SAMURAI, &[("rnd", 10, 2)]);
    assert_eq!(second, (true, CorpstatFlags::FEMALE, hero(1)));
    // a rank past the last gives the first entry
    let first = statue(RECORD, M::WIZARD, &[("rnd", 10, 9)]);
    assert_eq!(first, (true, CorpstatFlags::MALE, hero(0)));
    // an empty record names nobody, after the same draw
    assert_eq!(statue("", M::WIZARD, &[("rnd", 10, 2)]).2, None);
}

// C: topten.c readentry: the list ends at the first line with no points, or not of its form
#[test]
fn lines_older_than_3_3_have_two_letters() {
    let old = "3.2.3 500 0 3 5 0 20 1 961210 961201 7 VF Ann,killed by a jackal\n";
    let read = parse_record(&format!("{old}garbage\n{RECORD}"));
    let [ann] = &read[..] else {
        panic!("{read:?}");
    };
    let codes = [&ann.plrole, &ann.plrace, &ann.plgend, &ann.plalign].map(String::as_str);
    assert_eq!(codes, ["Val", "?", "Fem", "?"]);
    assert_eq!((ann.name.as_str(), ann.deathdate), ("Ann", 19_961_210));
}

// C: topten.c prscore, score_wanted
#[test]
fn the_scores_asked_for() {
    let record = parse_record(RECORD);
    let ask = |args: &str| {
        let args: Vec<String> = args.split_whitespace().map(String::from).collect();
        prscore(&record, &args, "nethack", Locale::En)
    };
    let who = |args: &str| -> Vec<char> {
        let lines = ask(args).join("\n");
        let after = |(at, name): (usize, &str)| lines[at + name.len()..].chars().next();
        lines.match_indices("Hero").filter_map(after).collect()
    };
    assert_eq!(who("all"), ['0', '1']);
    assert_eq!(who("-v all"), ['0', '1', '2']);
    assert_eq!(who("1"), ['0']);
    assert_eq!(who("-p Sam"), ['1']);
    assert_eq!(who("-v -r elf"), ['2']);
    assert_eq!(who("-u Hero1"), ['1']);
    assert_eq!(who("-uHero1 -W"), ['0', '1']);
    assert_eq!(who("-v"), ['2'], "her own, by the uid");
    let usage = "Usage: nethack -s [-v] <playertypes> [maxrank] [playernames]";
    let none = ask("");
    assert_eq!(none[1], "Cannot find any current entries for you.");
    assert_eq!(none[2..], [usage, "Player types are: [-p role] [-r race]"]);
    let nobody = &ask("-v bob -uann -p Tou")[1];
    assert_eq!(nobody, "Cannot find any entries for any of bob:ann:-p Tou.");
}
