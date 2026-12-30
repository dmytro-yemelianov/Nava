//! The form of a save: it holds the world it was made from, the game played on from it goes
//! as the game played without it, and a damaged one is refused.
//!
//! C reference: `save.c dosave`, `restore.c dorecover`.

use nethacked_agent::{AgentSession, Command, SAVE_FORMAT_VERSION};
use nethacked_data::roles::CharacterConfig;
use nethacked_data::ruleset::{Ruleset, RulesetRef};
use nethacked_sim::carry_over::{utotype, Goto};
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::{Direction, Locale, COLNO, ROWNO};
use serde_json::{json, Value};

const DIRS: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
];

/// The levels she goes through: down, back up to stored ones and on.
const WAY: [i16; 8] = [2, 3, 2, 1, 4, 3, 1, 2];

fn session(seed: u64) -> AgentSession {
    let mut s = AgentSession::new(seed).unwrap();
    s.set_locale(Locale::En).unwrap();
    s
}

fn restored(s: &AgentSession) -> AgentSession {
    AgentSession::restore(&s.save_bytes()).unwrap().0
}

/// She goes to level `to` of the main dungeon and walks about.
fn leg(s: &mut AgentSession, to: i16) {
    let w = s.world_mut();
    w.carry.goto = Goto {
        utotype: utotype::DEFERRED,
        utolev: (0, to),
        ..Goto::default()
    };
    w.step_menu_requested(ActionAst::Wait);
    for i in 0..24 {
        let command = match i % 6 {
            5 => Command::Search,
            n => Command::Move(DIRS[(n + i / 6) % 4]),
        };
        s.command(command, &[]);
    }
}

fn observation(s: &AgentSession) -> Value {
    serde_json::to_value(s.get_observation()).unwrap()
}

fn saved_world(s: &AgentSession) -> Value {
    let envelope: Value = serde_json::from_slice(&s.save_bytes()).unwrap();
    envelope["world"].clone()
}

/// The maps of every level of `w` that a save writes as runs, the current level first.
fn maps(w: &SimulationWorld) -> Vec<impl PartialEq + std::fmt::Debug + '_> {
    let stored = w.stored_levels.iter().map(|(_, s)| &s.level);
    let levels = std::iter::once(&w.level).chain(stored);
    levels
        .map(|l| (&l.tiles, &l.sq, &l.lit, &l.last_seen))
        .collect()
}

/// A load keeps the doors up to the last room's (C restore.c `rest_rooms`, `doorindex`): a
/// load of this kind changes nothing else. `got` gets the list of `want` back once it is seen
/// to be the start of it.
fn without_later_doors(got: &mut Value, want: &Value) {
    let doors = want["level"]["doors"].as_array().expect("doors");
    let kept = got["level"]["doors"].as_array().expect("doors");
    assert!(doors.starts_with(kept));
    got["level"]["doors"] = want["level"]["doors"].clone();
}

#[test]
fn a_loaded_world_is_the_world_that_was_saved() {
    for seed in [1, 7, 42] {
        let mut s = session(seed);
        for to in WAY {
            leg(&mut s, to);
            let loaded = restored(&s);
            assert_eq!(
                maps(loaded.world()),
                maps(s.world()),
                "seed {seed} level {to}"
            );
            let (mut got, want) = (saved_world(&loaded), saved_world(&s));
            without_later_doors(&mut got, &want);
            assert_eq!(got, want, "seed {seed} {to}");
        }
        assert!(s.world().stored_levels.len() >= 3, "seed {seed}");
    }
}

#[test]
fn a_game_played_on_from_saves_goes_as_the_game_without_them() {
    for seed in [1, 7, 42, 1234] {
        let mut plain = session(seed);
        let mut saver = session(seed);
        for to in WAY {
            saver = restored(&saver);
            leg(&mut plain, to);
            leg(&mut saver, to);
            assert_eq!(observation(&saver), observation(&plain), "seed {seed} {to}");
            assert_eq!(saver.messages(), plain.messages(), "seed {seed} {to}");
            assert_eq!(saved_world(&saver), saved_world(&plain), "seed {seed} {to}");
        }
        assert!(plain.world().stored_levels.len() >= 3, "seed {seed}");
    }
}

fn refusal(env: &Value) -> String {
    match AgentSession::restore(env.to_string().as_bytes()) {
        Ok(_) => panic!("restore accepted a bad save"),
        Err(message) => message,
    }
}

/// A save of `locale` that has a stored level.
fn two_levels(locale: Locale) -> Value {
    let mut s = session(42);
    leg(&mut s, 2);
    s.set_locale(locale).unwrap();
    serde_json::from_slice(&s.save_bytes()).unwrap()
}

/// The maps of a save that are written as runs, and a square of each.
fn maps_of_runs() -> [(&'static str, Value); 4] {
    [
        ("tiles", json!("Stone")),
        ("sq", json!(null)),
        ("lit", json!(false)),
        ("last_seen", json!(null)),
    ]
}

/// A save whose map of one kind, of the current or a stored level, is runs of these counts.
fn refused_as_unreadable(counts: &[u64]) {
    let good = two_levels(Locale::En);
    let mut older = good.clone();
    older["format"] = json!(SAVE_FORMAT_VERSION - 1);
    let unreadable = refusal(&older);
    for level in ["/world/level", "/world/stored_levels/0/1/level"] {
        for (map, square) in maps_of_runs() {
            let runs: Vec<Value> = counts.iter().map(|n| json!([n, square])).collect();
            let mut env = good.clone();
            env.pointer_mut(level).expect("a level")[map] = json!(runs);
            assert_eq!(refusal(&env), unreadable, "{level} {map} {counts:?}");
        }
    }
}

const AREA: u64 = (COLNO * ROWNO) as u64;

#[test]
fn the_squares_are_written_as_runs() {
    let env = two_levels(Locale::En);
    let level = &env["world"]["level"];
    for map in ["tiles", "sq", "last_seen"] {
        let runs = level[map].as_array().unwrap();
        assert!(runs.len() < COLNO * ROWNO / 2, "{map}");
        let filled: u64 = runs.iter().map(|r| r[0].as_u64().unwrap()).sum();
        assert_eq!(filled, AREA, "{map}");
    }
    assert!(env["world"].get("levels").is_none());
}

#[test]
fn a_run_that_fills_the_map_is_read() {
    for (map, square) in maps_of_runs() {
        let mut env = two_levels(Locale::En);
        env["world"]["level"][map] = json!([[AREA, square]]);
        assert!(AgentSession::restore(env.to_string().as_bytes()).is_ok());
    }
}

#[test]
fn runs_too_short_are_refused() {
    refused_as_unreadable(&[]);
    refused_as_unreadable(&[AREA - 1]);
}

#[test]
fn runs_too_long_are_refused() {
    refused_as_unreadable(&[AREA + 1]);
    refused_as_unreadable(&[AREA, 1]);
}

#[test]
fn a_run_of_no_squares_is_refused() {
    refused_as_unreadable(&[0, AREA]);
}

#[test]
fn a_huge_run_is_refused() {
    refused_as_unreadable(&[u64::MAX]);
    refused_as_unreadable(&[1 << 40]);
}

#[test]
fn runs_whose_sum_overflows_are_refused() {
    refused_as_unreadable(&[1, u64::MAX]);
}

// An older save is refused, in the language it was made in.
#[test]
fn an_older_save_is_refused() {
    for (locale, line) in [
        (Locale::En, "Version mismatch for the save file."),
        (Locale::Uk, "Версія файла збереження не збігається."),
    ] {
        let mut env = two_levels(locale);
        env["format"] = json!(SAVE_FORMAT_VERSION - 1);
        assert_eq!(refusal(&env), line);
    }
}

// A species of a pack is saved as its number in the rules, so other rules, even those of the
// same name, do not read the save.
#[test]
fn a_save_under_other_rules_is_refused() {
    let edited = RulesetRef {
        hash: "edited".into(),
        ..RulesetRef::vanilla()
    };
    for (locale, line) in [
        (
            Locale::En,
            concat!(
                "The save file needs the original rules, version ",
                env!("CARGO_PKG_VERSION"),
                " (edited); here: the original rules, version ",
                env!("CARGO_PKG_VERSION"),
                " (vanilla)."
            ),
        ),
        (
            Locale::Uk,
            concat!(
                "Файл збереження потребує: оригінальні правила, версія ",
                env!("CARGO_PKG_VERSION"),
                " (edited); тут: оригінальні правила, версія ",
                env!("CARGO_PKG_VERSION"),
                " (vanilla)."
            ),
        ),
    ] {
        let config = CharacterConfig::default();
        let mut s =
            AgentSession::new_with_ruleset(42, config, Ruleset::vanilla(), edited.clone()).unwrap();
        s.set_locale(locale).unwrap();
        let env: Value = serde_json::from_slice(&s.save_bytes()).unwrap();
        assert_eq!(refusal(&env), line);
    }
}
