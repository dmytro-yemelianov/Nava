//! The terminal under `--pack packs/examples/comfort`: the key `'`, `#explore` and the help.

use crate::app::App;
use crate::endgame::{asked_scores, end_without_input, set_context};
use crate::keys::help_lines;
use crate::top::{top_key, TopKey};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use nethacked_agent::datadir::{record_path, scores_dir, write_game};
use nethacked_agent::{AgentSession, Answer, Command, Reply};
use nethacked_data::CharacterConfig;
use nethacked_types::Locale;

/// A game of the pack at `packs/examples/comfort`, as `--pack` begins one.
pub(crate) fn comfort_session() -> AgentSession {
    let pack = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/examples/comfort");
    let (rules, of) = nethacked_pack::load_path(std::path::Path::new(pack)).unwrap();
    AgentSession::new_with_ruleset(1, CharacterConfig::default(), rules, of).unwrap()
}

fn app(session: AgentSession) -> App {
    App {
        session,
        seed: 1,
        message: String::new(),
        save_file: std::env::temp_dir().join("nethacked-comfort-unused.ned"),
        done: false,
        farewell: None,
        keeper: Default::default(),
        clip: Default::default(),
    }
}

fn quote(app: &mut App) -> TopKey {
    let key = KeyEvent::new(KeyCode::Char('\''), KeyModifiers::NONE);
    top_key(app, key)
}

#[test]
fn the_key_and_the_help_have_explore_in_a_comfort_game() {
    let mut comfort = app(comfort_session());
    assert!(matches!(quote(&mut comfort), TopKey::Run(Command::Explore)));
    for (locale, word) in [(Locale::En, "explore"), (Locale::Uk, "досліджувати")] {
        let lines = help_lines(&comfort.session.keymap(), locale);
        let row = lines.iter().find(|l| l.starts_with("' ")).unwrap();
        assert!(row.contains(word), "{row}");
    }
}

#[test]
fn the_original_rules_keep_the_key_unknown_and_out_of_the_help() {
    let mut vanilla = app(AgentSession::new(1).unwrap());
    let TopKey::Said(reply) = quote(&mut vanilla) else {
        panic!("the key is a command");
    };
    let text = match *reply {
        Reply::Done { messages, .. } => messages.join(" "),
        Reply::Refused { message } => message,
        other => panic!("{other:?}"),
    };
    assert_eq!(text, "Unknown command '''.");
    let lines = help_lines(&vanilla.session.keymap(), Locale::En);
    assert!(!lines.iter().any(|l| l.contains("explore)")));
}

/// A folder of the test's own.
fn folder(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("nh-comfort-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn a_comfort_game_ends_into_a_record_of_its_own_which_s_lists() {
    let dir = folder("end");
    let mut session = comfort_session();
    let own = scores_dir(&dir, &session.world().ruleset_ref);
    assert_ne!(own, dir);
    set_context(&mut session, &dir);
    session.command(Command::Quit, &[]);
    session.command(Command::Quit, &[Answer::YesNo('y')]);
    end_without_input(&mut app(session), &dir);
    let xlog = std::fs::read_to_string(own.join("xlogfile")).unwrap();
    assert!(xlog.contains("death=quit"), "{xlog}");
    assert!(own.join("dumplog").is_dir());
    for file in ["xlogfile", "record", "dumplog"] {
        assert!(!dir.join(file).exists(), "{file}");
    }
    // `-s` reads the folder of the rules it is given
    std::fs::write(record_path(&own), LINE).unwrap();
    let asked = |dir: &std::path::Path| asked_scores(dir, &[], "Ann", Locale::En).join("\n");
    assert!(asked(&own).contains("Ann"), "{}", asked(&own));
    assert!(!asked(&dir).contains("killed"), "{}", asked(&dir));
    let _ = std::fs::remove_dir_all(&dir);
}

const LINE: &str =
    "3.7.0 500 0 1 1 0 12 0 20261210 20261210 501 Val Hum Fem Neu Ann,killed by a newt\n";

#[test]
fn a_saved_comfort_game_goes_on_with_its_rules_under_the_pack() {
    let dir = folder("save");
    std::fs::create_dir_all(&dir).unwrap();
    let save = dir.join("Hero.ned");
    write_game(&save, &comfort_session().save_bytes()).unwrap();
    let pack = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/examples/comfort");
    let (rules, of) = nethacked_pack::load_path(std::path::Path::new(pack)).unwrap();
    let mode = Default::default();
    let restored = crate::restore_session(rules, &of, &save, mode).unwrap();
    let (session, ..) = restored.expect("a save").expect("restored");
    assert!(session.has_explore());
    let _ = std::fs::remove_dir_all(&dir);
}
