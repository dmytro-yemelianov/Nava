//! The terminal under `--pack packs/examples/comfort`: the key `'`, `#explore` and the help.

use crate::app::App;
use crate::keys::help_lines;
use crate::top::{top_key, TopKey};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use nethacked_agent::{AgentSession, Command, Reply};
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
